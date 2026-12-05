// rivet: verifies REQ-034
//! jig names on given files (--files) and standard input (--stdin): the same
//! judgement, report and exit codes as on the git index, read from disk or
//! stdin instead. The names below are synthetic.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SHAPES: &str = "(?i)\\b[a-z0-9][a-z0-9-]*\\.(local|lan|internal)\\b\n";
const NAME: &str = "gw-1.lan";

fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("jig-names-given-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("shapes.txt"), SHAPES).unwrap();
    for (rel, text) in files {
        let p = d.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    d
}

fn jig(dir: &Path, args: &[&str], stdin: Option<&str>) -> (i32, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_jig"))
        .args(args)
        .current_dir(dir)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(text) = stdin {
        c.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    }
    let o = c.wait_with_output().unwrap();
    let mut out = String::from_utf8_lossy(&o.stdout).into_owned();
    out += &String::from_utf8_lossy(&o.stderr);
    (o.status.code().unwrap_or(-1), out)
}

#[test]
fn given_files_are_judged_without_printing_the_match() {
    let d = dir(
        "files",
        &[
            ("docs/a.md", &format!("x\nssh {NAME}\n")),
            ("b.md", "clean\n"),
        ],
    );
    let (code, out) = jig(
        &d,
        &[
            "names",
            "--patterns",
            "shapes.txt",
            "--files",
            "docs/a.md",
            "b.md",
        ],
        None,
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("docs/a.md:2: matches pattern #1"), "{out}");
    assert!(
        out.contains(
            "names: 2 file(s) scanned, 0 binary, 0 allowed, 1 finding(s) for 1 pattern(s)"
        ),
        "{out}"
    );
    assert!(!out.contains(NAME), "{out}");
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--files", "b.md"],
        None,
    );
    assert_eq!(code, 0, "{out}");
}

#[test]
fn stdin_is_judged_as_one_file_named_stdin() {
    let d = dir("stdin", &[]);
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--stdin"],
        Some(&format!("ok\n{NAME}\n")),
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("<stdin>:2: matches pattern #1"), "{out}");
    assert!(!out.contains(NAME), "{out}");
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--stdin"],
        Some("see www.example.com\n"),
    );
    assert_eq!(code, 0, "{out}");
    // Empty input is one empty file: nothing matches.
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--stdin"],
        Some(""),
    );
    assert_eq!(code, 0, "{out}");
}

#[test]
fn the_report_is_the_same_as_on_the_index() {
    let files = [
        ("docs/a.md", format!("x\nssh {NAME}\n")),
        ("nas-3.lan.md", "y\n".to_string()),
    ];
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    let d = dir("same", &refs);
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(args)
                .status()
                .unwrap()
                .success()
        )
    };
    git(&["init", "-q"]);
    git(&["add", "docs/a.md", "nas-3.lan.md"]);
    let index = jig(&d, &["names", "--patterns", "shapes.txt", "."], None);
    let given = jig(
        &d,
        &[
            "names",
            "--patterns",
            "shapes.txt",
            "--files",
            "docs/a.md",
            "nas-3.lan.md",
        ],
        None,
    );
    assert_eq!(index, given);
    assert_eq!(index.0, 1);
    assert!(
        index
            .1
            .contains("<tracked path 2>: its path matches pattern #1"),
        "{}",
        index.1
    );
    // JSON too.
    let index = jig(
        &d,
        &["--format", "json", "names", "--patterns", "shapes.txt", "."],
        None,
    );
    let given = jig(
        &d,
        &[
            "--format",
            "json",
            "names",
            "--patterns",
            "shapes.txt",
            "--files",
            "docs/a.md",
            "nas-3.lan.md",
        ],
        None,
    );
    assert_eq!(index, given);
}

#[test]
fn given_files_are_read_from_disk_not_the_index() {
    let d = dir("disk", &[("a.md", "clean\n")]);
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(args)
                .status()
                .unwrap()
                .success()
        )
    };
    git(&["init", "-q"]);
    git(&["add", "a.md"]);
    std::fs::write(d.join("a.md"), format!("{NAME}\n")).unwrap();
    assert_eq!(
        jig(&d, &["names", "--patterns", "shapes.txt", "."], None).0,
        0
    );
    assert_eq!(
        jig(
            &d,
            &["names", "--patterns", "shapes.txt", "--files", "a.md"],
            None
        )
        .0,
        1
    );
}

#[test]
fn the_allow_file_applies_to_given_paths() {
    let d = dir(
        "allow",
        &[("a.md", &format!("{NAME}\n")), ("allow.txt", "a.md\n")],
    );
    let (code, out) = jig(
        &d,
        &[
            "names",
            "--patterns",
            "shapes.txt",
            "--allow",
            "allow.txt",
            "--files",
            "a.md",
        ],
        None,
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("skipped (allow file): a.md"), "{out}");
}

#[test]
fn a_missing_file_or_a_directory_could_not_run() {
    let d = dir("missing", &[("sub/a.md", "x\n")]);
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--files", "nope.md"],
        None,
    );
    assert_eq!(code, 2, "{out}");
    let (code, out) = jig(
        &d,
        &["names", "--patterns", "shapes.txt", "--files", "sub"],
        None,
    );
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("is a directory"), "{out}");
}

#[test]
fn files_stdin_and_a_directory_exclude_each_other() {
    let d = dir("conflict", &[("a.md", "x\n")]);
    for args in [
        &["names", "--patterns", "shapes.txt", ".", "--files", "a.md"][..],
        &[
            "names",
            "--patterns",
            "shapes.txt",
            "--stdin",
            "--files",
            "a.md",
        ][..],
        &["names", "--patterns", "shapes.txt", ".", "--stdin"][..],
    ] {
        assert_eq!(jig(&d, args, Some("")).0, 2, "{args:?}");
    }
}
