//! `jig release-notes`: judges a release body against the fleet release-note
//! shape (release-execution step 5c, kiln v0.9.1's notes; see
//! `jig docs release-notes`). Pure text; reading a published release through
//! the GitHub API lives in main.rs.

use std::sync::LazyLock;

use regex::Regex;

/// What the notes are for.
pub struct Target<'a> {
    /// OWNER/REPO.
    pub repo: &'a str,
    /// The workflow file that signs, e.g. release.yml.
    pub workflow: &'a str,
    pub tag: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    /// 1-based line, 0 when the finding is about the whole body.
    pub line: usize,
    pub detail: String,
}

impl Finding {
    pub fn render(&self) -> String {
        if self.line == 0 {
            format!("{}: {}", self.rule, self.detail)
        } else {
            format!("{} line {}: {}", self.rule, self.line, self.detail)
        }
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub failures: Vec<Finding>,
    pub warnings: Vec<Finding>,
}

const ISSUER: &str = "https://token.actions.githubusercontent.com";

struct Line<'a> {
    n: usize,
    text: &'a str,
    /// Inside a fenced code block (fence lines included).
    code: bool,
}

fn lines(body: &str) -> Vec<Line<'_>> {
    let mut v = Vec::new();
    let mut fenced = false;
    for (i, text) in body.lines().enumerate() {
        let t = text.trim_start();
        let fence = t.starts_with("```") || t.starts_with("~~~");
        if fence {
            fenced = !fenced;
        }
        v.push(Line {
            n: i + 1,
            text,
            code: fence || fenced,
        });
    }
    v
}

/// A level-2 heading's words, lowercased: "## Known limitations" -> "known limitations".
fn h2(l: &Line) -> Option<String> {
    if l.code {
        return None;
    }
    let t = l.text.trim_end();
    let rest = t.strip_prefix("## ")?;
    Some(
        rest.trim()
            .trim_end_matches('#')
            .trim()
            .to_ascii_lowercase(),
    )
}

fn is_list_item(t: &str) -> bool {
    static LI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*([-*+]|\d+[.)])\s+\S").unwrap());
    LI.is_match(t)
}

fn is_table(t: &str) -> bool {
    t.trim_start().starts_with('|')
}

/// The lines under a level-2 heading, up to the next one: (heading line, body).
fn section<'a, 'b>(ls: &'b [Line<'a>], name: &str) -> Option<(usize, &'b [Line<'a>])> {
    let start = ls.iter().position(|l| h2(l).as_deref() == Some(name))?;
    let end = ls[start + 1..]
        .iter()
        .position(|l| h2(l).is_some())
        .map_or(ls.len(), |p| start + 1 + p);
    Some((ls[start].n, &ls[start + 1..end]))
}

static CHECKABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?ix)
        `[^`]+`                                              # a command or exact output
        | \b(more|less|fewer|greater|longer|shorter)\s+than\s+\d
        | \b(at\s+most|at\s+least|over|under|above|below)\s+\d
        | \d+(\.\d+)?\s*(ms|s|sec|seconds?|min|minutes?|h|%|x|times|[kmg]i?b)\b
        | \bexit(s|ed)?\s+(code\s+)?\d
        | \bother\s+than\b
        | \b(differs?|different)\s+from\b",
    )
    .unwrap()
});

static RUN_EVIDENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https://github\.com/[^/\s]+/[^/\s]+/actions/runs/\d+|\brun\s+\d{6,}\b").unwrap()
});

static CODE_SPAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([^`]+)`").unwrap());
static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bv?\d+\.\d+\.\d+\b").unwrap());
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z][A-Za-z0-9_-]{1,}").unwrap());

/// A backticked command that names its tool version, e.g. `meld v0.70.0 fuse ...`.
fn versioned_command(t: &str) -> bool {
    CODE_SPAN
        .captures_iter(t)
        .any(|c| VERSION.is_match(&c[1]) && WORD.is_match(&c[1]) && c[1].contains(' '))
}

/// Logical lines: backslash-continued lines joined, each with its first line number.
fn joined(ls: &[Line]) -> Vec<(usize, String)> {
    let mut v: Vec<(usize, String)> = Vec::new();
    let mut cont = false;
    for l in ls {
        let t = l.text.trim_end();
        let (body, more) = match t.strip_suffix('\\') {
            Some(b) => (b, true),
            None => (t, false),
        };
        if cont {
            if let Some(last) = v.last_mut() {
                last.1.push(' ');
                last.1.push_str(body.trim());
            }
        } else {
            v.push((l.n, body.to_string()));
        }
        cont = more;
    }
    v
}

/// The value of `--flag value`, `--flag=value` or `--flag 'value'` in a command line.
fn flag_value(cmd: &str, flag: &str) -> Option<String> {
    let toks: Vec<&str> = cmd.split_whitespace().collect();
    for (i, t) in toks.iter().enumerate() {
        let v = if *t == flag {
            toks.get(i + 1).copied()
        } else {
            t.strip_prefix(flag).and_then(|r| r.strip_prefix('='))
        };
        if let Some(v) = v {
            return Some(
                v.trim_matches(|c| c == '\'' || c == '"' || c == '`')
                    .to_string(),
            );
        }
    }
    None
}

/// RN3: a cosign verify-blob command whose identity is exactly this release's.
fn identity(ls: &[Line], t: &Target) -> Result<(), (usize, String)> {
    static ID: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^https://github\.com/([^/]+/[^/]+)/\.github/workflows/([^@]+)@refs/tags/(.+)$")
            .unwrap()
    });
    let want = format!(
        "https://github.com/{}/.github/workflows/{}@refs/tags/{}",
        t.repo, t.workflow, t.tag
    );
    let cmds: Vec<(usize, String)> = joined(ls)
        .into_iter()
        .filter(|(_, s)| s.contains("cosign verify-blob"))
        .collect();
    if cmds.is_empty() {
        return Err((
            0,
            format!(
                "no `cosign verify-blob` command; give one with --certificate-identity '{want}'"
            ),
        ));
    }
    let mut first_err = None;
    for (n, cmd) in &cmds {
        let err = match (
            flag_value(cmd, "--certificate-identity"),
            flag_value(cmd, "--certificate-oidc-issuer"),
        ) {
            (None, _) if cmd.contains("--certificate-identity-regexp") => {
                format!(
                    "the verify command uses --certificate-identity-regexp; give the exact identity '{want}'"
                )
            }
            (None, _) => format!("the verify command has no --certificate-identity; give '{want}'"),
            (Some(id), _) if id != want => match ID.captures(&id) {
                Some(c) if &c[1] != t.repo => {
                    format!("identity names repository {}, this is {}", &c[1], t.repo)
                }
                Some(c) if &c[2] != t.workflow => {
                    format!(
                        "identity names workflow {}, the signing workflow is {}",
                        &c[2], t.workflow
                    )
                }
                Some(c) if &c[3] != t.tag => {
                    format!("identity names refs/tags/{}, the tag is {}", &c[3], t.tag)
                }
                _ => format!("identity '{id}' is not '{want}'"),
            },
            (Some(_), None) => {
                format!("the verify command has no --certificate-oidc-issuer {ISSUER}")
            }
            (Some(_), Some(iss)) if iss != ISSUER => {
                format!("the issuer is {iss}, not {ISSUER}")
            }
            (Some(_), Some(_)) => return Ok(()),
        };
        first_err.get_or_insert((*n, err));
    }
    Err(first_err.unwrap_or((0, String::new())))
}

pub fn check(body: &str, t: &Target) -> Report {
    let ls = lines(body);
    let mut r = Report::default();
    let fail = |r: &mut Report, rule, line, detail: String| {
        r.failures.push(Finding { rule, line, detail })
    };

    // RN1: prose before the first level-2 heading (a "# title" line is fine).
    let first_h2 = ls.iter().position(|l| h2(l).is_some()).unwrap_or(ls.len());
    let prose = ls[..first_h2].iter().any(|l| {
        let t = l.text.trim();
        !l.code && !t.is_empty() && !t.starts_with('#') && !is_table(t) && !is_list_item(l.text)
    });
    if !prose {
        fail(
            &mut r,
            "RN1 opening",
            0,
            "no opening paragraph before the first ## heading".into(),
        );
    }

    // RN2: ## Changes with a list.
    match section(&ls, "changes") {
        None => fail(&mut r, "RN2 changes", 0, "no '## Changes' section".into()),
        Some((n, s)) if !s.iter().any(|l| !l.code && is_list_item(l.text)) => fail(
            &mut r,
            "RN2 changes",
            n,
            "'## Changes' has no list item".into(),
        ),
        _ => {}
    }

    // RN3: the exact signing identity.
    if let Err((n, d)) = identity(&ls, t) {
        fail(&mut r, "RN3 identity", n, d);
    }

    // RN4: ## Known limitations with content.
    match section(&ls, "known limitations") {
        None => fail(
            &mut r,
            "RN4 limitations",
            0,
            "no '## Known limitations' section".into(),
        ),
        Some((n, s)) if s.iter().all(|l| l.text.trim().is_empty()) => fail(
            &mut r,
            "RN4 limitations",
            n,
            "'## Known limitations' is empty".into(),
        ),
        _ => {}
    }

    // RN5: ## Falsification statement: "This release is wrong if" and a checkable condition.
    match section(&ls, "falsification statement") {
        None => fail(
            &mut r,
            "RN5 falsification",
            0,
            "no '## Falsification statement' section".into(),
        ),
        Some((n, s)) => {
            let phrase = s.iter().position(|l| {
                l.text
                    .to_ascii_lowercase()
                    .contains("this release is wrong if")
            });
            match phrase {
                None => fail(
                    &mut r,
                    "RN5 falsification",
                    n,
                    "the section does not say 'This release is wrong if'".into(),
                ),
                Some(p) => {
                    let conditions = &s[p..];
                    let items: Vec<&Line> =
                        conditions.iter().filter(|l| is_list_item(l.text)).collect();
                    let pool: Vec<&Line> = if items.is_empty() {
                        conditions.iter().collect()
                    } else {
                        items
                    };
                    if !pool.iter().any(|l| CHECKABLE.is_match(l.text)) {
                        fail(
                            &mut r,
                            "RN5 falsification",
                            n,
                            "no checkable condition (a command in backticks, or a number with a comparison or unit)"
                                .into(),
                        );
                    }
                }
            }
        }
    }

    // Warnings.
    let table = ls
        .windows(2)
        .any(|w| !w[0].code && is_table(w[0].text) && w[1].text.trim_start().starts_with("|-"));
    let table = table
        || ls
            .windows(2)
            .any(|w| !w[0].code && is_table(w[0].text) && w[1].text.contains("---"));
    if !table {
        r.warnings.push(Finding {
            rule: "RW1 evidence",
            line: 0,
            detail: "no evidence table".into(),
        });
    }
    // A backticked command in the falsification section is a prediction
    // (`demo --version` prints ...), not evidence; look before it.
    let falsify_at = ls
        .iter()
        .position(|l| h2(l).as_deref() == Some("falsification statement"))
        .unwrap_or(ls.len());
    let evidence = ls.iter().any(|l| RUN_EVIDENCE.is_match(l.text))
        || ls[..falsify_at]
            .iter()
            .any(|l| !l.code && versioned_command(l.text));
    if !evidence {
        r.warnings.push(Finding {
            rule: "RW2 run",
            line: 0,
            detail: "no run link, 'run <id>', or backticked command with its tool version".into(),
        });
    }
    r
}
