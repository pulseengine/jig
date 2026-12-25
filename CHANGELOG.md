# Changelog

jig is below 1.0 (REQ-020). Callers pin the record commit that follows each
signed tag, never the tag commit (docs/releasing.md). Releases before v0.1.6
are described in their GitHub release notes.

## Unreleased

- Every job in the workflows has a time limit, and a test keeps it so
  (REQ-035). docs/adopting.md: read a failed job's log before a rerun.
- release.yml refuses a tagged commit that is not on main, and files that do
  not match SHA256SUMS.txt, before it publishes; it also stops when it cannot
  tell whether the release exists (REQ-037). Planted controls show each
  refusal red without a release.
- Adds a control for the guard check.

## v0.1.12

- Updates plant to v0.8.2 in `baseline / guard`, `baseline / controls` and
  jig's own CI. Its guard accepts one form of self-hosted `runs-on`; callers
  convert their lines in the PR that bumps jig (docs/adopting.md). A red guard
  now says so.
- serde 1.0.229 -> 1.0.230 in Cargo.lock (1.0.229 is yanked; #57).
- wasmtime 51.0.0 -> 51.0.2 in the varve pin, ci.yml and release.yml (#59,
  #60).

## v0.1.11 (2026-12-09)

- Security: serde_json 1.0.154 -> 1.0.157 in Cargo.lock (RUSTSEC-2026-0649,
  -0650, -0659; #55). The v0.1.10 binaries carry 1.0.154.
- `jig names --files FILE...` and `jig names --stdin` (REQ-034): the same
  check, report and exit codes as on the git index, on files read from disk
  or on standard input (`<stdin>`). No git is needed, so the wasm component
  can check pasted text in a browser (jig#53). Controls names-files-planted
  and names-stdin-planted.

## v0.1.10 (2026-12-05)

- README rewritten as a front page: what jig is, why, a quick start that
  downloads and verifies the signed release, status, and links. The caller
  guide and check list moved to `docs/adopting.md` unchanged.
  `docs/replays/` holds jig 0.1.9 run on fresh clones of relay, gale and
  pulseengine.eu, output unedited.
- `jig names` no longer reports values that are not private (REQ-033):
  `.local` in a file name, wasm-ld `GOT.*.internal`, `*.svc.cluster.local`,
  RFC 5737 addresses, RFC 2606 names and `example-user`, and dotted AADL
  names in `.aadl` code. A span ends where the name ends (`nas.example.lan`
  still matches). Each span is blanked before matching, so a
  private-looking name on the same line still matches (controls
  names-benign-n1..n6). On relay's 7 shapes across 30 local checkouts (jig excluded),
  48 findings in 10 repositories dropped, all of these kinds.
- release.yml: the release body is `docs/release-notes/<tag>.md`, written in
  the version bump PR, and the tag run checks it with `jig release-notes`
  (the jig it built) before anything is signed; a missing file or a red
  check stops the release. CI checks the notes for the Cargo.toml version
  when the file exists. `docs/release-notes/v0.1.9.md` is jig v0.1.9's
  notes rewritten in the shape, as the example. Owner review: this changes
  the signing path.
- `jig release-notes --tag <TAG> [FILE]`: judges release notes against the
  fleet shape (kiln v0.9.1, release-execution step 5c): an opening
  paragraph, `## Changes`, a `cosign verify-blob` command with the exact
  `--certificate-identity` for the repository, workflow and tag and the
  Actions issuer, `## Known limitations`, and `## Falsification statement`
  saying "This release is wrong if" with a checkable condition. No evidence
  table or run reference is a warning. Reads a file, or the published
  release through the API (REQ-032, `jig docs release-notes`). Ten planted
  controls, one per missing part plus wrong-tag, wrong-repository and
  regexp identities. kiln v0.9.1 passes; jig's own v0.1.9 notes do not yet
  (no Changes, Known limitations or Falsification statement); jig's
  release.yml adopts the shape in a separate PR for the owner's review.
- `jig --help` groups its 10 commands under Checks, Fleet rules and Docs
  (clap 4 has one subcommand heading, so the list is hand-written; a test
  keeps it in step with the subcommands).
- `jig cli-help -- <BIN>`: judges a binary's `-h` and `--help`, every
  subcommand's, and an unknown flag against the fleet help rules CH1 to CH7
  (width at terminal widths 60, 80 and 120 under a pty and with COLUMNS,
  capped at 100; descriptions kept right of the names; 60-character command
  descriptions; 8 commands per heading; no requirement ids, issue refs or
  versions; exit codes; a short `-h` and an `Examples:` section). The
  thresholds are org defaults in jig (`org/cli-help.toml`) with a
  numbers-only repo override in `.github/jig-cli-help.toml`; no allow file
  (REQ-031, `jig docs cli-help`, owner 2026-11-28). Ten planted controls,
  one per rule plus a fixture with an over-long line and 9 ungrouped
  commands that must report both. Callers opt in through the composite
  action (`command: cli-help`); varve is the pilot.
- cli-help follows the owner's wording (rule 7b): CH2 judges the top-level
  command list only, CH3 passes commands grouped under several headings,
  CH4 skips versions inside `code spans` and catches REQ-NAME-001 style ids.
  Found by running it on varve main (#414): no width finding at any width,
  and the remaining findings are 13 requirement ids in varve's help.
- **CLI change:** clap's generated `help` subcommand is gone, so `jig help`
  and `jig help <command>` now exit 2; use `jig --help` and
  `jig <command> --help`. No pulseengine repository runs `jig help` (GitHub
  code search, 2026-11-28).
- jig's own help passes cli-help: command descriptions are short (the docs
  pointer moved to the long help), lines wrap to the terminal up to 100
  columns, and the top-level `--help` has examples.
- CI: the advisory kiln job runs again on kiln v0.9.1, which ships kiln#737
  and ends the hang on x86_64 Linux (kiln#748). Still advisory and still
  component mode; no required check changes.

## v0.1.9 (2026-11-27)

- CI runs jig's wasm32-wasip2 build under wasmtime 51.0.0 and compares
  stdout, stderr and exit code with the native binary on four inputs,
  one of them a planted unpinned `uses:` (REQ-028). The plant control
  `wasm-native-differs` shows the comparison goes red on one changed line.
- wasm32-wasip2: exit code 2 (cannot judge) now reaches the host as 2, not
  1. On WASI, jig flushes stdout and stderr and calls
  `std::process::exit`, which needs Rust 1.100's exit-with-code import.
- `jig docs caller`: a caller must require `required / verdict` and
  `baseline / guard`, or it merges past a red verdict (warte#227); two
  `gh api` commands check it from a maintainer shell. design.md adds the
  same line to the adoption checklist (owner, 2026-11-27).
- CI: advisory job `kiln` fuses the wasm32-wasip2 jig with meld 0.70.0
  (`--reproducible --memory multi`, fused twice, byte-identical) and runs
  it under kiln 0.9.0 against native jig on REQ-028's four inputs
  (REQ-029). It never gates: continue-on-error, listed in the verdict's
  advisory. Each kiln call is capped at 120 s and a timeout reads "kiln
  hung (kiln#748)"; the job is capped at 20 minutes.
  Parked behind `KILN_PARKED: "true"`: kiln 0.9.0 hung on its first call on
  the x86_64 Linux runner (merge-group run 46029354661), as for sieve; it
  comes back with the kiln release that ships kiln#737.
  Unparked in component mode (`kiln --wasi --component --dir .`, no import
  map), the mode in which ordeal#354 ran on kiln 0.9.0 on x86_64 Linux
  without a hang (kiln#748).
  It hung in component mode too (jig#40) and is parked again until kiln
  v0.9.1 ships #737.
- release.yml: each release also ships `jig-<tag>-wasm32-wasip2.wasm`, jig
  as a WASI 0.2 component, checked under wasmtime 51.0.0 against native jig
  from the same commit before signing; it is covered by SHA256SUMS.txt and
  its cosign signature and has SLSA provenance (REQ-030). First in the next
  tagged release.

## v0.1.8 (2026-11-27)

- `jig confined`: judges runner confinement by what the kernel refuses (a
  write outside the grants, a read of a denied path, on targets the job's
  own user owns), after a positive control; `ZWINGER_*` env vars are
  labels only (REQ-027, `jig docs confined`).
- baseline: the guard job carries the confinement probe on zwinger's decoy
  paths, inert while `JIG_CONFINED` is "false". It turns on in a later
  change together with the `confined` runner label, once a confined runner
  is online (DD-020; owner approved the joint zwinger proposal 2026-11-27).
  Nothing changes for callers today.
- `jig docs names`: pre-check a shapes file with `jig names`, not grep -E.

## v0.1.7 (2026-11-26)

- `jig names`: refuses a tracked file that matches one of the caller's
  private-name patterns, and prints the file, line and pattern index, never
  the match (REQ-026, jig#17, `jig docs names`).
- baseline: **new required input `names-patterns`** (breaking on bump). The
  pins job runs `jig names` with it: a tracked file of shape patterns that
  name no real host, or `none` to opt out (logged). Empty, or a path that is
  not tracked, is red. `none` raises a `names: off` warning annotation and
  a job summary line, so an opted-out repo shows in the run. `names-allow`
  names a tracked allow file. Exact names are not accepted as an input:
  GitHub prints a step's env values in the log before the step runs
  (owner, 2026-11-25: shape patterns only, fail closed).
- A grouped monthly Dependabot config (github-actions and cargo; planted
  fixtures under ci-controls/fixtures are excluded).

## v0.1.6 (2026-11-25)

- supply: every Cargo workspace found from the tracked Cargo.toml files
  needs a committed Cargo.lock, unless the new `lockfile-census` input lists
  it with an issue and a reason (REQ-025, `jig lockfiles`, `jig docs
  lockfiles`). Before, a nested workspace whose lock was never committed
  passed.
- supply: fixed a vacuous pass. Three tests used `cmd | grep -q .` under
  pipefail; on a long list the writer's SIGPIPE made the test false and the
  check was skipped, including the `audit: none` guard. They now capture
  the list and test it.
