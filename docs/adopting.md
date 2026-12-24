# Adopting jig

How a repository calls jig's reusable workflows, and what jig checks. The
README has the short version; `jig docs` prints the reference for each check.

## What the baseline checks

- the fail-closed fork guard, so fork code never reaches self-hosted runners
  (plant guard);
- the lockfile and audit check over every `Cargo.lock` and
  `package-lock.json`, and Bazel's lockfile mode. Every Cargo workspace needs
  a committed lock, unless the `lockfile-census` input names a census that
  lists it with an issue and a reason (`jig docs lockfiles`);
- the private-name check: no tracked file or path matches the caller's
  shape patterns (input `names-patterns`, a tracked file, or `none`; empty
  is red), and a finding never prints the match (`jig docs names`);
- the runner confinement probe (inert until a confined runner is online):
  on a runner labelled `confined`, a write and a read on zwinger's decoy
  paths must be refused by the kernel; `ZWINGER_*` env vars are labels,
  never evidence (`jig docs confined`);
- the action-pin check: every `uses:` is a 40-hex SHA and every Rust
  toolchain a literal version (`jig pins`);
- the verdict's reading of sieve: a skip passes only for a class the
  caller's own sieve classify job did not select;
- a required aggregator, `required / verdict`, that is red on any failure,
  cancellation, unselected skip, empty `needs` or caller job missing from
  `needs` (`jig verdict`), and checks the caller workflow's shape
  (`jig caller`).

[plant](https://github.com/pulseengine/plant) plants a bad input for each
check to prove it can go red; jig runs its own (`ci-controls.toml`) and
shows that stand-ins which cannot fail are reported FAIL-OPEN
(`ci-controls.stand-in.toml`).

## How a repo calls it

```yaml
on:
  pull_request:          # never a paths filter
  merge_group:
permissions:
  contents: read

jobs:
  baseline:
    uses: pulseengine/jig/.github/workflows/baseline.yml@<40-hex-sha>
    with:
      audit: cargo-audit
      controls-only: "fmt-unformatted lock-stale required-sees-failure"

  classify:              # sieve's own classify step, as sieve documents it
    runs-on: ...
    outputs: { run_all: ..., build: ... }
    steps: [...]

  build:
    needs: classify
    if: ${{ !cancelled() && (needs.classify.result != 'success' || needs.classify.outputs.build != 'false') }}
    runs-on: ${{ (github.event_name == 'push' || (github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository)) && fromJSON('["self-hosted","linux","x64","light"]') || 'ubuntu-24.04' }}
    steps: [...]

  required:
    needs: [baseline, classify, build]
    if: always()
    uses: pulseengine/jig/.github/workflows/required.yml@<40-hex-sha>
    with:
      needs-json: ${{ toJSON(needs) }}
      never-skip: "clippy"
```

- Pin both calls to the same full commit SHA, never a tag or branch. A jig
  change reaches a repo only through that repo's own bump PR.
- The caller adds `trusted_workflows = ["pulseengine/jig/.github/workflows/*.yml"]`
  to its `plant-guard.toml`.
- jig and plant v0.8.2 accept only the `runs-on` form above. A bump from a jig
  commit that pins plant v0.5.0 converts all of the caller's self-hosted lines
  in the same PR: no plant version accepts both forms. A workflow with only
  schedule, workflow_dispatch, push or release triggers may instead use plain
  self-hosted labels with an `[[exempt]]` entry in `plant-guard.toml`.
- Classification is the caller's: keep sieve's classify step as your own job
  (any class names; sieve check-workflows verifies the form). The verdict
  reads its outputs (`classifier-job`, default `classify`) and counts a class
  as selected unless its output is exactly `false`.
- The classify job's checkout needs `fetch-depth: 0` and no `filter:`. sieve
  reads both sides of the diff, and its leaf scoping (`scope_leaf_edits`) reads
  file contents: with a shallow or blobless clone it falls back to selecting
  every class. That is fail closed, but every PR then runs everything.
- Read a failed job's log before you rerun it, and write the reason down. In a
  job that is neither advisory nor delegated, a failed download and a real
  fault turn the verdict red alike, and a rerun can hide a fault that shows only sometimes.
- Rust toolchains are exact versions. The one exception is an advisory
  canary on `toolchain: stable`: a job with `continue-on-error: true` that no
  other job needs (except the job calling jig's required.yml), listed in
  `advisory`. `jig pins` prints it as an advisory
  canary, and the verdict refuses any continue-on-error job outside
  `advisory`.
- The caller grants `permissions: contents: read` at the top (or
  `read-all`, or only read/none scopes); `jig caller` is red on a missing
  block or any write scope there.
- A job judged by the caller's own aggregator (for example a Kani gate over a
  matrix) is passed as `delegated: "kani-x86=kani-gate"`; the aggregator must
  be never-skip and list the job in its `needs`.

One check as a step, without the workflows:

```yaml
- uses: pulseengine/jig@<40-hex-sha>
  with:
    command: pins
```

## Local use

```sh
cargo build --release
target/release/jig pins .
target/release/jig verdict --self-test
target/release/jig docs
JIG=$PWD/target/release/jig plant ci-controls.toml
```

