// rivet: verifies REQ-032
//! jig release-notes: the shape rules on the library, the reference notes
//! (kiln v0.9.1, tests/fixtures) and the fixture CLI run on the binary. The
//! planted variants are the notes-* controls in ci-controls.toml.

use std::process::Command;

use jig::relnotes::{Target, check};

const KILN: &str = include_str!("fixtures/kiln-v0.9.1-notes.md");
const DEMO: &str = include_str!("../ci-controls/fixtures/release-notes/notes.md");

fn kiln() -> Target<'static> {
    Target {
        repo: "pulseengine/kiln",
        workflow: "release.yml",
        tag: "v0.9.1",
    }
}

fn demo() -> Target<'static> {
    Target {
        repo: "pulseengine/demo",
        workflow: "release.yml",
        tag: "v1.2.3",
    }
}

fn rules(body: &str, t: &Target) -> Vec<&'static str> {
    check(body, t).failures.iter().map(|f| f.rule).collect()
}

#[test]
fn the_reference_notes_pass_with_no_warning() {
    let r = check(KILN, &kiln());
    assert!(r.failures.is_empty(), "{:?}", r.failures);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

#[test]
fn the_reference_notes_fail_for_another_tag() {
    let t = Target {
        tag: "v0.9.2",
        ..kiln()
    };
    let r = check(KILN, &t);
    assert_eq!(r.failures.len(), 1, "{:?}", r.failures);
    assert_eq!(
        r.failures[0].detail,
        "identity names refs/tags/v0.9.1, the tag is v0.9.2"
    );
}

#[test]
fn a_different_signing_workflow_is_named() {
    let t = Target {
        workflow: "publish.yml",
        ..kiln()
    };
    let r = check(KILN, &t);
    assert!(
        r.failures[0]
            .detail
            .contains("workflow release.yml, the signing workflow is publish.yml"),
        "{:?}",
        r.failures
    );
}

#[test]
fn identity_and_issuer_are_enough_without_bundle_or_files() {
    let body = DEMO.replace(
        "cosign verify-blob --bundle SHA256SUMS.txt.cosign.bundle \\\n",
        "cosign verify-blob \\\n",
    );
    let body = body.replace("  SHA256SUMS.txt\n```", "```");
    assert!(
        rules(&body, &demo()).is_empty(),
        "{:?}",
        check(&body, &demo()).failures
    );
    // --flag=value and double quotes are the same identity.
    let body = DEMO.replace(
        "--certificate-identity 'https://github.com/pulseengine/demo/.github/workflows/release.yml@refs/tags/v1.2.3'",
        "--certificate-identity=\"https://github.com/pulseengine/demo/.github/workflows/release.yml@refs/tags/v1.2.3\"",
    );
    assert!(rules(&body, &demo()).is_empty());
}

#[test]
fn a_wrong_or_missing_issuer_fails() {
    let body = DEMO.replace(
        "https://token.actions.githubusercontent.com",
        "https://accounts.example",
    );
    assert_eq!(rules(&body, &demo()), vec!["RN3 identity"]);
    let body = DEMO.replace(
        "  --certificate-oidc-issuer https://token.actions.githubusercontent.com \\\n",
        "",
    );
    assert_eq!(rules(&body, &demo()), vec!["RN3 identity"]);
}

#[test]
fn a_title_alone_is_not_an_opening() {
    let body = "# demo v1.2.3\n\n| a | b |\n|---|---|\n\n## Changes\n- x\n";
    assert!(rules(body, &demo()).contains(&"RN1 opening"));
}

#[test]
fn headings_must_be_level_two() {
    let body = DEMO.replace("## Changes", "### Changes");
    assert!(rules(&body, &demo()).contains(&"RN2 changes"));
    let body = DEMO.replace("## Changes\n", "## changes\n");
    assert!(
        rules(&body, &demo()).is_empty(),
        "headings are case-insensitive"
    );
}

#[test]
fn an_empty_limitations_section_fails() {
    let body = DEMO.replace("- Inputs above 8 MiB are refused.\n", "");
    assert_eq!(rules(&body, &demo()), vec!["RN4 limitations"]);
}

#[test]
fn falsification_needs_the_phrase_and_a_checkable_condition() {
    for (cond, ok) in [
        ("- `demo --version` prints anything else.", true),
        ("- startup takes more than 1.0 s.", true),
        ("- the check exits 2 on a valid input.", true),
        ("- it uses over 300 MB of memory.", true),
        ("- it is slow.", false),
        ("- users are unhappy with it.", false),
    ] {
        let body = format!(
            "{}## Falsification statement\nThis release is wrong if:\n{cond}\n",
            DEMO.split("## Falsification statement").next().unwrap()
        );
        assert_eq!(rules(&body, &demo()).is_empty(), ok, "{cond}");
    }
}

#[test]
fn evidence_warnings_never_fail() {
    let body = DEMO
        .replace("| input | demo 1.2.2 | demo 1.2.3 |\n|---|---|---|\n| 4 MB fixture, x86_64 Linux | 6.8 s | 0.1 s |\n", "")
        .replace(" (demo run 123456789)", "");
    let r = check(&body, &demo());
    assert!(r.failures.is_empty(), "{:?}", r.failures);
    let w: Vec<_> = r.warnings.iter().map(|f| f.rule).collect();
    assert_eq!(w, vec!["RW1 evidence", "RW2 run"]);
    // A backticked command with its tool version is evidence too.
    let body = body.replace(
        "This is a patch release",
        "Measured with `meld v0.70.0 fuse --reproducible`. This is a patch release",
    );
    let w: Vec<_> = check(&body, &demo())
        .warnings
        .iter()
        .map(|f| f.rule)
        .collect();
    assert_eq!(w, vec!["RW1 evidence"]);
}

fn jig(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_jig"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn the_binary_judges_a_file() {
    let (code, out) = jig(&[
        "release-notes",
        "--tag",
        "v1.2.3",
        "--repo",
        "pulseengine/demo",
        "ci-controls/fixtures/release-notes/notes.md",
    ]);
    assert_eq!(code, 0, "{out}");
    let (code, out) = jig(&[
        "release-notes",
        "--tag",
        "v1.2.4",
        "--repo",
        "pulseengine/demo",
        "ci-controls/fixtures/release-notes/notes.md",
    ]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("the tag is v1.2.4"), "{out}");
}

#[test]
fn a_missing_file_is_exit_2() {
    let (code, out) = jig(&[
        "release-notes",
        "--tag",
        "v1.2.3",
        "--repo",
        "pulseengine/demo",
        "no-such-notes.md",
    ]);
    assert_eq!(code, 2, "{out}");
}
