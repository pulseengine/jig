//! Private-name guard (jig#17): tracked files must not contain a match of a
//! caller's private-name patterns. Pure judgement; the binary lists the
//! tracked files and reads them.
//!
//! A finding names the file, the line and the pattern's index, never the
//! matched text: baseline logs are public, and echoing a hostname would leak
//! it again.

use regex::bytes::Regex;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// One pattern, numbered from 1 in file order (comments and blanks skipped).
pub struct Pattern {
    pub index: usize,
    pub re: Regex,
}

/// `file` is the path as git prints it, or `<tracked path N>` when the path
/// itself matches a pattern (see [`label`]). `line` 0 means the path matched.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub pattern: usize,
}

#[derive(Debug, Default)]
pub struct Report {
    pub scanned: usize,
    pub binary: usize,
    pub allowed: Vec<String>,
    pub findings: Vec<Finding>,
}

/// Parse a patterns file: one Rust regex per line, `#` starts a comment line,
/// blank lines are skipped. A bad pattern is an error that names its index
/// and line number but not its text.
pub fn parse_patterns(text: &str) -> Result<Vec<Pattern>, String> {
    let mut out = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let index = out.len() + 1;
        let re = Regex::new(line)
            .map_err(|_| format!("pattern #{index} (line {}) is not a valid regex", n + 1))?;
        if re.is_match(b"") {
            return Err(format!(
                "pattern #{index} (line {}) matches the empty string, so it would match every line",
                n + 1
            ));
        }
        out.push(Pattern { index, re });
    }
    Ok(out)
}

/// Parse an allow file: one repository-relative path per line; a path ending
/// in `/` allows everything under that directory. `#` starts a comment line.
/// Wildcards, absolute paths and `..` are refused.
pub fn parse_allow(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.contains(['*', '?', '[', ']', '{', '}']) {
            return Err(format!(
                "allow line {}: wildcards are not accepted; list paths",
                n + 1
            ));
        }
        if line.starts_with('/') || line.starts_with("./") || line.split('/').any(|c| c == "..") {
            return Err(format!(
                "allow line {}: give a path relative to the repository root",
                n + 1
            ));
        }
        out.push(line.to_string());
    }
    Ok(out)
}

fn allowed(path: &str, allow: &[String]) -> bool {
    allow.iter().any(|a| {
        if a.ends_with('/') {
            path.starts_with(a.as_str())
        } else {
            path == a
        }
    })
}

/// Binary: a NUL byte in the first 8000 bytes (git's own heuristic). Counted
/// for the summary only: binary files are scanned too.
pub fn is_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8000).any(|b| *b == 0)
}

/// Spans that look like a private name to the usual shapes but name nothing
/// private (see `jig docs names`, "Not private"). Each is blanked to spaces
/// before the caller's patterns run, so a real name beside one still matches.
static BENIGN: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    // A benign name must end where the host name ends: `x.example.lan` is
    // not under .example, so the span may not stop before `.lan`.
    const END: &str = r"(?:$|[^A-Za-z0-9.-]|\.(?:$|[^A-Za-z0-9-]))";
    [
        // N1: .local in a file name: a dotfile (.bazelrc.local, .env.local)
        // or a config file name with an extension after it
        // (settings.local.json). Documentation extensions are not exempt.
        format!(r"(?:^|[\s/'`=(\x22])(?P<n>\.[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*\.local){END}"),
        format!(r"(?P<n>\b[A-Za-z0-9_-]+\.local\.(?:json|jsonc|toml|ya?ml|ini|conf|cfg|env|properties|xml|js|cjs|mjs|ts)){END}"),
        // N2: wasm-ld's GOT symbols.
        format!(r"(?P<n>\bGOT\.(?:data|func|mem)\.internal){END}"),
        // N3: Kubernetes in-cluster service names.
        format!(r"(?P<n>\b(?:[A-Za-z0-9-]+\.)*svc\.cluster\.local){END}"),
        // N4: RFC 5737 documentation addresses, not inside a longer address.
        r"(?:^|[^A-Za-z0-9.-])(?P<n>(?:192\.0\.2|198\.51\.100|203\.0\.113)\.[0-9]{1,3})(?:$|[^A-Za-z0-9.-]|\.(?:$|[^A-Za-z0-9-]))".to_string(),
        // N5: RFC 2606 reserved names, and the placeholder user example-user.
        format!(r"(?i)(?P<n>\b(?:[a-z0-9-]+\.)*(?:example\.(?:com|net|org)|[a-z0-9-]+\.(?:example|test|invalid))){END}"),
        r"\bexample-user\b".to_string(),
    ]
    .iter()
    .map(|s| Regex::new(s).unwrap())
    .collect()
});

/// N6: an AADL dotted name (Sensor.impl, Pkg.internal) in AADL code, outside
/// comments (`--`) and string literals, in a .aadl file.
static AADL_DOTTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*)+\b").unwrap());

/// Blank each match of `re` that starts in `from..to`. Only the group named
/// `n` is blanked when the pattern has one: the characters around it that the
/// pattern checks stay, and the next search starts right after the name, so
/// two names separated by one space are both found.
fn blank(out: &mut [u8], re: &Regex, from: usize, to: usize) {
    // Borrowed, not copied: a line with many string literals calls this once
    // per segment, and a copy each time would be quadratic in the line.
    let hay = &out[..to];
    let mut spans = Vec::new();
    let mut pos = from;
    while pos <= to {
        let Some(c) = re.captures_at(hay, pos) else {
            break;
        };
        let m = c.name("n").unwrap_or_else(|| c.get(0).unwrap());
        spans.push((m.start(), m.end()));
        pos = if m.end() > pos { m.end() } else { pos + 1 };
    }
    for (s, e) in spans {
        out[s..e].fill(b' ');
    }
}

/// The line with every benign span blanked (see [`BENIGN`]). `path` decides
/// the file-type rules (AADL).
pub fn mask<'a>(path: &str, line: &'a [u8]) -> Cow<'a, [u8]> {
    mask_with(line, path.to_ascii_lowercase().ends_with(".aadl"))
}

fn mask_with(line: &[u8], aadl: bool) -> Cow<'_, [u8]> {
    if !aadl && !BENIGN.iter().any(|re| re.is_match(line)) {
        return Cow::Borrowed(line);
    }
    let mut out = line.to_vec();
    for re in BENIGN.iter() {
        blank(&mut out, re, 0, line.len());
    }
    if aadl {
        // Code segments only: stop at a comment, skip string literals.
        let mut seg = 0;
        let mut i = 0;
        let mut code_end = line.len();
        let mut in_str = false;
        while i < line.len() {
            match line[i] {
                b'"' if in_str => {
                    in_str = false;
                    seg = i + 1;
                }
                b'"' => {
                    blank(&mut out, &AADL_DOTTED, seg, i);
                    in_str = true;
                }
                b'-' if !in_str && line.get(i + 1) == Some(&b'-') => {
                    code_end = i;
                    break;
                }
                _ => {}
            }
            i += 1;
        }
        if !in_str && seg < code_end {
            blank(&mut out, &AADL_DOTTED, seg, code_end);
        }
    }
    Cow::Owned(out)
}

/// Scan one file's bytes line by line (split on `\n`). The patterns match
/// bytes, so a file that is not UTF-8 or holds a NUL is scanned like any
/// other: skipping it would let one NUL byte hide a name.
pub fn scan_file(path: &str, bytes: &[u8], patterns: &[Pattern]) -> Vec<Finding> {
    scan_file_as(path, path, bytes, patterns)
}

/// [`scan_file`], with `real` the tracked path (for the file-type rules) and
/// `shown` the label printed in findings.
pub fn scan_file_as(shown: &str, real: &str, bytes: &[u8], patterns: &[Pattern]) -> Vec<Finding> {
    let path = shown;
    let mut out = Vec::new();
    for (n, line) in bytes.split(|b| *b == b'\n').enumerate() {
        // A CRLF line is matched without its \r, so `$` anchors as in LF.
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let masked = mask(real, line);
        let line: &[u8] = &masked;
        for p in patterns {
            if p.re.is_match(line) {
                out.push(Finding {
                    file: path.to_string(),
                    line: n + 1,
                    pattern: p.index,
                });
            }
        }
    }
    out
}

/// A path matches when the pattern matches the whole path, any component, or
/// each dot-separated piece or dot-ended prefix of one, so an anchored pattern
/// (`^host-[0-9]+$`) still finds `docs/host-7.md`.
pub fn path_matches(path: &str, p: &Pattern) -> bool {
    // Benign spans (a .bazelrc.local file name) are blanked first, per
    // component, so they do not match through the pieces either. The AADL
    // rule is for code lines, never for path names.
    let masked: Vec<String> = path
        .split('/')
        .map(|c| String::from_utf8_lossy(&mask_with(c.as_bytes(), false)).into_owned())
        .collect();
    let whole = masked.join("/");
    p.re.is_match(whole.as_bytes())
        || masked.iter().any(|c| {
            // The component, each dot-separated piece of it, and each prefix
            // that ends before a dot: host-7.tar.gz tries host-7.tar.gz,
            // host-7, tar, gz, host-7 and host-7.tar.
            let dots = c.match_indices('.').map(|(i, _)| &c[..i]);
            std::iter::once(c.as_str())
                .chain(c.split('.'))
                .chain(dots)
                .any(|s| p.re.is_match(s.as_bytes()))
        })
}

/// How a tracked path may be printed: the path itself, or `<tracked path N>`
/// (N counts from 1 in `git ls-files` order) when the path matches a
/// pattern, so a private name in a file name is never printed either.
pub fn label(path: &str, n: usize, patterns: &[Pattern]) -> String {
    if patterns.iter().any(|p| path_matches(path, p)) {
        format!("<tracked path {n}>")
    } else {
        path.to_string()
    }
}

/// Judge every tracked file: its path, then its content. `read` returns a
/// file's bytes (a symlink's target text, as git stores it), or None when it
/// is tracked but absent from the tree (deleted, not staged): such a file is
/// skipped, since nothing of it is published from this tree.
pub fn check(
    tracked: &BTreeSet<String>,
    patterns: &[Pattern],
    allow: &[String],
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Report {
    let mut rep = Report::default();
    for (i, path) in tracked.iter().enumerate() {
        let shown = label(path, i + 1, patterns);
        if allowed(path, allow) {
            rep.allowed.push(shown);
            continue;
        }
        for p in patterns {
            if path_matches(path, p) {
                rep.findings.push(Finding {
                    file: shown.clone(),
                    line: 0,
                    pattern: p.index,
                });
            }
        }
        let Some(bytes) = read(path) else { continue };
        if is_binary(&bytes) {
            rep.binary += 1;
        }
        rep.scanned += 1;
        rep.findings
            .extend(scan_file_as(&shown, path, &bytes, patterns));
    }
    rep
}
