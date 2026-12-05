//! `jig docs [topic]`: short embedded docs (PulseEngine CLI convention).

const VERDICT: &str = "\
jig verdict: the required / verdict decision (REQ-001, REQ-002, REQ-005)

  jig verdict --needs needs.json --workflow .github/workflows/ci.yml \\
      [--self-job required] [--baseline-job baseline] \\
      [--classifier-job classify] \\
      [--never-skip 'a b'] [--advisory c,d] [--delegated job=aggregator] \\
      [--record record.json] [--format text|json]
  jig verdict --self-test

needs.json is the JSON of ${{ toJSON(needs) }}. The built-in decision table
always runs first; a disagreeing row is exit 1 (\"self-test row N disagrees\").

Red (exit 1), one reason line each, if:
  - needs is empty;
  - the baseline job is absent or not success (with --baseline-job \"\" no
    baseline is judged: another required verdict must judge it, REQ-024);
  - a non-advisory job failed or was cancelled;
  - any result is not success/failure/cancelled/skipped;
  - a non-advisory job was skipped and it is never-skip, run_all is true, its
    class (needs.<classifier>.outputs.<class> in its if:) is selected, or no
    class can be read from its if:;
  - the classifier job is in needs but skipped, failed or cancelled;
  - a workflow job (except the self job and advisory jobs) is missing from
    needs, or a needs key is not a workflow job;
  - a job with continue-on-error (anything but a literal false) is not in
    --advisory: its result reads success even when it fails (REQ-021).

Classes: each caller keeps its own classify job (any id, default `classify`,
--classifier-job) whose outputs are the adopter's own sieve class names plus
run_all. There is no fixed class vocabulary and the baseline job has no class
outputs; a gated job's if: reads needs.<classifier>.outputs.<class> (the old
needs.baseline.outputs.<class> form names no class, so a skip is red). A
class is selected unless the classifier's output for it is exactly \"false\":
a missing output is selected (fail closed), and run_all == \"true\" selects
every class. If the classifier job is absent from needs, or did not succeed,
every class counts as selected, so any class-gated skip is red. The baseline
job keeps its own rule: it must be present and success. A repo without sieve
needs no classifier job; it simply has no class-gated jobs.

--delegated <job>=<aggregator> (repeatable; comma or space separated pairs,
REQ-015): the delegated job's own result is not judged (not failure, not
skip, not completeness; it may be absent from needs; an unknown result string
is still red). Red instead if: the aggregator is absent from needs or not
success; the aggregator is not also in --never-skip; the aggregator's job in
the workflow does not list the delegated job in its needs: (scalar or
sequence); the delegated job is not a workflow job, is the baseline or self
job, or is delegated to itself; the aggregator is itself delegated. A
malformed pair is exit 2.

--record <file> (REQ-023) also writes one JSON record (schema jig.record.v1):
the verdict, exit code and reasons, the needs JSON as given (the classifier
outputs and every job's result), the options, and the GitHub context from
GITHUB_REPOSITORY, GITHUB_WORKFLOW_REF, GITHUB_EVENT_NAME, GITHUB_REF,
GITHUB_SHA, JIG_HEAD_SHA, GITHUB_RUN_ID and GITHUB_RUN_ATTEMPT (null when
unset). A record that cannot be written is exit 2, even after a green
verdict line. required.yml uploads it as the artifact jig-record-<attempt>,
kept 90 days, readable by anyone who can read the repository's Actions runs.
Risk: the record keeps every job output the caller passes in needs for 90
days. GitHub drops an output that contains a registered secret, but not
other sensitive values; a caller must not put such values in job outputs.

Exit: 0 passed, 1 failed or nothing compared, 2 could not run (bad args,
unreadable or unparseable input, workflow without jobs, YAML merge key).
";

const PINS: &str = "\
jig pins: every action and toolchain is pinned (REQ-008)

  jig pins [DIR] [--format text|json]

Scans DIR/.github/workflows/*.yml|yaml and every action.yml|yaml below DIR
(not target/ or .git/), as parsed YAML. Violations:
  - uses: not ./local, docker://image@sha256:<64 hex>, or
    owner/repo[/path]@<40 lowercase hex> (tags, branches, short or uppercase
    SHAs and ${{ }} expressions are refused);
  - dtolnay/rust-toolchain without with.toolchain of the form N.N[.N] or
    nightly-YYYY-MM-DD (stable, beta, nightly are refused), except
    toolchain: stable in an advisory canary: a job with continue-on-error:
    true (literally) that no other job needs, except the job calling
    jig's required.yml. Each canary is printed as
    'advisory canary: <file> job <id>' and must be in the verdict's
    --advisory (REQ-021);
  - a run: with `cargo +nightly` not followed directly by -YYYY-MM-DD;
  - a run: with pip install / pip3 install / python -m pip install lacking
    --require-hashes;
  - a local uses: ./path naming no file the scan read (missing, symlinked,
    in the skipped root target/, or outside the repository);
  - a file that does not parse or uses a YAML merge key.
Findings are file:line. No file found is exit 1 (nothing was compared).

Blind to: the run: checks read shell text, not a parsed shell. Indirection
(`p=pip; $p install`, eval, a script file the step calls) is not seen.
When in doubt they fail closed (unbalanced quotes, option values).
An advisory canary's own steps are not limited: one that publishes, or
whose upload another workflow consumes, is not seen; review canary jobs.

Exit: 0 passed, 1 failed or nothing compared, 2 could not run.
";

const CALLER: &str = "\
jig caller: the shape of a caller workflow (REQ-017)

  jig caller --workflow .github/workflows/ci.yml \\
      [--required-job required] [--baseline-job baseline] [--format text|json]

Red (exit 1), one reason line each, if:
  - on: (scalar, sequence or mapping form) lacks pull_request or merge_group;
  - pull_request or merge_group has paths, paths-ignore, branches,
    branches-ignore or types (merge_group types: [checks_requested] is the
    one allowed value);
  - on: has pull_request_target at all;
  - the required job is missing, its if: is not exactly always() or
    ${{ always() }} (whitespace ignored), or its needs: misses any other job;
  - the baseline job is missing or does not use
    <path>/.github/workflows/baseline.yml@<40 lowercase hex>, the required job
    does not use <path>/.github/workflows/required.yml@<40 hex>, or the two
    SHAs differ;
  - the workflow has no top-level permissions:, has one other than read-all
    (write-all, an expression), or a scope other than read or none (REQ-022).

--baseline-job \"\" (REQ-024): this workflow hosts no baseline, because its
verdict is one of several (one per workflow) and another required verdict
judges the baseline. jig caller then prints a note saying so, and is red if
any job here calls baseline.yml. It cannot see the other workflows: whether
some required verdict hosts the baseline is checked by temper (temper#106)
over the repository's required contexts.

Blind to: job-level permissions: a job may still widen its own token.
Blind to: the classify job's checkout. It needs fetch-depth: 0 and no
filter:, or sieve falls back to every class (fail closed, slow).
Blind to: branch protection. A caller that wires jig but does not require
its checks merges past a red verdict (warte#227, 2026-11-27). Reading
protection needs admin scope, which a caller's contents: read token lacks,
so check it from a maintainer shell after adopting:

  gh api repos/OWNER/REPO/branches/main/protection \\
      --jq '.required_status_checks.contexts'
  gh api repos/OWNER/REPO/rules/branches/main \\
      --jq '.[] | select(.type == \"required_status_checks\")
            | .parameters.required_status_checks[].context'

Between them the two lists must contain \"required / verdict\" and
\"baseline / guard\". A ruleset or classic protection may hold them; the
first command answers 404 \"Branch not protected\" when only a ruleset applies.

Exit: 0 passed, 1 failed, 2 could not run (unreadable or unparseable
workflow, YAML merge key, no jobs mapping).
";

const LOCKFILES: &str = "\
jig lockfiles: every Cargo workspace has a committed lock (REQ-025)

  jig lockfiles [DIR] [--census lockfile-census.toml] [--format text|json]

DIR is a git work tree (default .). Every tracked Cargo.toml outside a
target/ directory is resolved to its workspace root with cargo
locate-project --workspace. Red (exit 1), one reason line each, if:
  - a workspace has no Cargo.lock that is both on disk and tracked, and the
    census does not list its root manifest;
  - cargo cannot resolve a manifest's workspace;
  - a census listing is malformed: not exactly manifest, issue and reason
    (non-empty strings), a wildcard (* ? [ ] { }), a path not as git
    ls-files prints it, an issue other than #N or owner/repo#N, an unknown
    key, or a top-level key other than [[lockfree]];
  - a census listing is stale: the file is not tracked, a Cargo.toml that
    is not a workspace root, or a workspace that has a committed lock;
  - a manifest is listed more than once.
A malformed listing exempts nothing. The census format is gale's
tools/xtask/lockfile-census.toml:

  [[lockfree]]
  manifest = \"crates/demo/Cargo.toml\"
  issue = \"#534\"
  reason = \"Built only by a local script CI does not run.\"

A listing that is not a Cargo.toml (MODULE.bazel) must be tracked and well
formed but is not judged further: Bazel locks are the bazel input's.
baseline.yml's supply runs this with the lockfile-census input, then checks
every tracked Cargo.lock under --locked and audits it.

Blind to: whether a listed workspace really is never built; that is the
reason's claim, reviewed in the census change.

Exit: 0 passed, 1 failed or no tracked Cargo.toml (nothing compared),
2 could not run (not a git work tree, census unreadable or not TOML).
";

const NAMES: &str = "\
jig names: no tracked file contains a private name (REQ-026)

  jig names [DIR] --patterns FILE [--allow FILE] [--format text|json]
  jig names --files FILE... --patterns FILE [--allow FILE]
  jig names --stdin --patterns FILE [--allow FILE]

DIR is a git work tree (default .). Every file in its index (git ls-files)
that is not allowed is read as git will publish it, from the index blob
(git cat-file), not from the work tree, and matched line by line as bytes;
a filter or working-tree-encoding cannot change what is scanned. Stage a
change (git add) before checking it. Binary and non-UTF-8 files are
scanned too: skipping them would let one NUL byte hide a name. Red (exit 1)
with one line per finding:

  docs/setup.md:12: matches pattern #2

A finding names the file, the line and the pattern's index, never the
matched text: CI logs of public repositories are public, and printing the
name would leak it again. Patterns match anywhere in a line; anchors
(^ $) anchor to the line, and a CRLF line is matched without its CR.
Paths are matched too: as a whole, per component, and per dot-separated
piece and dot-ended prefix of a component (host-7.tar.gz tries host-7).
A path that matches is a finding (\"<path>: its path matches pattern
#n\"), and wherever it would be printed it reads <tracked path N> instead,
N being its line in git ls-files output. A symlink is scanned as its blob,
the target text; a submodule has no blob here and is skipped.

Patterns file: one Rust regex per line; blank lines and lines starting with
# are skipped; patterns are numbered from 1 in file order. Use (?i) for
case-insensitive matching. A pattern that matches the empty string is
refused. A patterns file with no patterns is red (nothing compared).
Pre-check a shapes file with jig names itself, not grep -E: \\b and other
Rust regex syntax are not POSIX ERE; git grep -E on macOS reported no
match for \\b where there were matches, not an error (warte, 2026-11-26).

Allow file: one repository-relative path per line; a path ending in / allows
everything under that directory. Wildcards, absolute paths and .. are
refused. Each allowed path is printed as skipped.

Keep exact private names out of public repositories: a tracked list of them
is itself the leak. Shape patterns that name nothing (for example
[a-z]+-ci-[0-9]+) can be tracked.

Given files and standard input (REQ-034): --files reads each path from
disk, as given, instead of the index; --stdin reads standard input as one
file named <stdin>. Patterns, the allow file, the masks below, path
matching, the report and the exit codes are the same as for the index,
and no git is needed, so the wasm component can check pasted text. Paths
are matched as written: give them relative to where the files will be
published, since an absolute path into a home directory can match a
home-path shape. A directory, a missing or unreadable file, or a path that
is not UTF-8 is exit 2.

Not private (REQ-033): before matching, these spans are blanked, so a
name beside one on the same line is still found. A span ends where the
name ends: nas.example.lan is not under .example.
  N1 .local in a file name: a dotfile (.bazelrc.local, .env.local) or a
     config file name (settings.local.json; not .md or .txt)
  N2 wasm-ld symbols GOT.data.internal, GOT.func.internal, GOT.mem.internal
  N3 Kubernetes in-cluster names, *.svc.cluster.local
  N4 RFC 5737 documentation addresses 192.0.2.x, 198.51.100.x, 203.0.113.x
  N5 RFC 2606 reserved names (example.com, .net, .org, *.example, *.test,
     *.invalid) and the placeholder user example-user
  N6 in .aadl files, dotted AADL names in code (Sensor.impl, Bus.lan);
     comments (--) and string literals are still matched

baseline.yml's pins job runs jig names with the names-patterns input (a
tracked shapes file, or none to opt out, reported as a \"names: off\"
warning and job summary line; empty or untracked is red) and
names-allow; exact names are not taken as an input, since GitHub prints a
step's env values in the log before the step runs.

Blind to: git history (it stops new leaks, it does not scrub old ones);
a host name used as an AADL identifier (N6) or as the stem of a config
file name (N1);
names split across lines, encoded (base64, URL escapes) or compressed
(inside an archive or image format); untracked and generated files (in index mode); text
outside the repository (issues, pull request text, release notes).

Exit: 0 passed, 1 a finding or no patterns, 2 could not run (not a git work
tree, a tracked path that is not UTF-8, a file that exists but cannot be
read, a bad pattern or allow line).
";

const CONFINED: &str = "\
jig confined: is this job confined? Judged by what the kernel refuses (REQ-027)

  jig confined --granted DIR --write PATH --read PATH [--format text|json]

First a positive control: a file created, written and read back under DIR
(a granted directory, $RUNNER_TEMP in CI) must work, or nothing can be
judged (exit 2). Then two probes:
  - write: create a new file next to PATH (a unique name is appended);
  - read: open PATH (a directory is listed).
A probe counts as confined only when it fails with EACCES (or, off Linux,
EPERM) although Unix permissions plainly allow it: the target (for write,
its directory) is owned by the job's user and the owner bits allow the
access. A target owned by anyone else is not judged, since group bits, ACL
entries or supplementary groups could refuse it; on Linux EPERM is not
judged, since an immutable or append-only attribute gives it; a target
whose stat fails is not judged, since an ancestor without search
permission refuses that too (Landlock does not restrict stat). Such a
refusal proves nothing and is \"cannot judge\". A probe that succeeds is
\"NOT confined\"; a probe file it created is removed.

ZWINGER_PROFILE and ZWINGER_GRANTS are printed only as set or unset, as
labels: any earlier step can write them through GITHUB_ENV, so they are
never evidence. Paths and label values are not printed.

baseline.yml's guard job runs this against zwinger's decoy paths
(/var/lib/zwinger-probe/write-target and /var/lib/zwinger-probe/secret,
which the deployment configuration creates outside every grant, owned by
the runner user) when JIG_CONFINED is \"true\" and the runner is
self-hosted. While JIG_CONFINED is \"false\" the steps do not run. It turns
\"true\" only together with adding \"confined\" to the guard job's runs-on,
once the runner operator reports a confined runner online. A GitHub-hosted
(fork) runner prints \"confined: not applicable\"; the skip keys on
runner.environment, never on a missing label.

Blind to: grants other than the two probed paths (a profile that grants
more than it should elsewhere passes; zwinger's own checks cover the
profile); network confinement; a probe binary swapped on the runner (it is
fetched by pinned sha256, not re-checked).

Exit: 0 confined (both probes refused by the kernel), 1 not confined (a
probe succeeded), 2 could not judge (positive control failed, a target is
missing, the permissions already refuse it, or another errno).
";

const CLI_HELP: &str = "\
jig cli-help: a binary's -h and --help follow the fleet help rules (REQ-031)

  jig cli-help [--config FILE] [--format text|json] -- BIN [ARGS...]

BIN is the repository's own built binary (ARGS: leading arguments, e.g. a
multi-call name). jig runs BIN -h and BIN --help, then each subcommand's -h
and --help (clap's `help` subcommand skipped) down to `depth` levels, and
BIN [sub] --jig-cli-help-unknown-flag. Every -h and --help runs seven times:
without a terminal with COLUMNS=60, 80 and 120; under a pseudo-terminal of
60, 80 and 120 columns (COLUMNS unset); and without a terminal, COLUMNS
unset. Exit 0 no finding, 1 findings, 2 could not judge (BIN does not start,
a call takes over 10 s, or a bad config). Unix only.

One line per finding, with the modes it was seen in:
  CH1  width       a line wider than the run allows: min(width, 100), and
                   100 without a terminal. Help must follow the terminal: a
                   tool that always wraps at 80 is red at 60.
  CH1b separable   in a list, a description or its continuation starts in
                   the name column (wrapped under the names). A description
                   on its own line must sit 4 or more columns deeper.
  CH2  desc        a description over 60 characters in the top-level command
                   list.
  CH3  ungrouped   over 8 commands under one heading with no other command
                   heading; commands grouped under several headings pass.
  CH4  refs        a requirement id (REQ-12, DD-3, REQ-NAME-001), an issue ref
                   (#12) or a version (v1.2, 1.2.3) in help text. Skipped: the
                   Usage line, Examples, clap's [default: ...] brackets, and
                   versions inside `code spans` (example values).
  CH5  exit        -h or --help exits non-zero or prints nothing.
  CH6  unknown     an unknown flag does not exit 2.
  CH7  short-long  -h longer than --help, or the top-level --help has no
                   'Examples:' section.

For clap: enable the `wrap_help` feature and set max_term_width = 100; put
the short text in `about` and the long text and examples in `long_about` /
`after_long_help`. clap 4 lists subcommands under one heading, so over 8
commands needs a hand-written grouped list in `help_template`.

Thresholds: the org defaults are built into jig (width_cap 100, widths
[60, 80, 120], desc_max 60, per_heading_max 8, depth 3). A repository may
change the numbers in .github/jig-cli-help.toml (read when present, or
--config FILE); each run prints every changed value. No rule can be turned
off and no finding exempted; an unknown key is exit 2.

In CI, after the release build (opt-in; baseline.yml cannot see the binary):
  - uses: pulseengine/jig@<record SHA>
    with:
      command: cli-help
      args: -- target/release/<tool>
";

const RELEASE_NOTES: &str = "\
jig release-notes: release notes follow the fleet shape (REQ-032)

  jig release-notes --tag TAG [--repo OWNER/REPO] [--workflow release.yml]
      [--format text|json] [FILE]

FILE is the release body before publishing; without FILE jig reads release
TAG of the repository through the GitHub API (curl; GITHUB_TOKEN or GH_TOKEN
is passed on curl's stdin when set). --repo defaults to GITHUB_REPOSITORY,
else the github.com origin remote. Exit 0 no failure (warnings may print),
1 a rule failed, 2 could not judge (no file, no repo, the API refused).

Failures, one line each:
  RN1 opening        no prose before the first ## heading (a # title line,
                     a table or a list alone is not an opening).
  RN2 changes        no '## Changes' section with a list item.
  RN3 identity       no `cosign verify-blob` command with
                     --certificate-identity 'https://github.com/REPO/.github/
                     workflows/WORKFLOW@refs/tags/TAG' and
                     --certificate-oidc-issuer
                     https://token.actions.githubusercontent.com, both exact
                     (a -regexp identity does not count). The finding names
                     the part that differs: repository, workflow or tag.
  RN4 limitations    no '## Known limitations' section, or an empty one.
  RN5 falsification  no '## Falsification statement' saying 'This release
                     is wrong if' with at least one checkable condition: a
                     command in backticks, or a number with a comparison or
                     unit (more than 2.0 s, exit 2, over 300 MB, other than).

Warnings (never fail):
  RW1 evidence       no Markdown table.
  RW2 run            no run link (.../actions/runs/ID), no 'run ID', and no
                     backticked command with its tool version before the
                     falsification statement.

Headings are level 2 and match case-insensitively. In a release job, run it
on the notes file before the release is created:
  - uses: pulseengine/jig@<record SHA>
    with:
      command: release-notes
      args: --tag ${{ github.ref_name }} --repo ${{ github.repository }} notes.md
";

pub const TOPICS: [(&str, &str, &str); 8] = [
    (
        "verdict",
        "the required / verdict decision and its self-test",
        VERDICT,
    ),
    ("pins", "action, toolchain and pip pin check", PINS),
    ("caller", "caller workflow shape check", CALLER),
    (
        "lockfiles",
        "every Cargo workspace has a committed lock",
        LOCKFILES,
    ),
    ("names", "no tracked file contains a private name", NAMES),
    (
        "confined",
        "runner confinement judged by kernel refusals",
        CONFINED,
    ),
    (
        "cli-help",
        "a binary's help follows the fleet rules",
        CLI_HELP,
    ),
    (
        "release-notes",
        "release notes follow the fleet shape",
        RELEASE_NOTES,
    ),
];

pub fn list() -> String {
    let mut s = String::from("jig docs topics:\n");
    for (name, about, _) in TOPICS {
        s += &format!("  {name:<10} {about}\n");
    }
    s += "Run `jig docs <topic>` to print one.\n";
    s
}

pub fn topic(name: &str) -> Option<&'static str> {
    TOPICS.iter().find(|(n, _, _)| *n == name).map(|t| t.2)
}
