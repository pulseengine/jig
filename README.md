# jig

jig is a shared CI baseline for GitHub repositories: two reusable workflows
that a repository calls, pinned by commit SHA, plus the Rust checker they run.

## Vision

Every repository needs the same handful of CI checks: no fork code on
self-hosted runners, pinned actions, committed lockfiles, no private host
names in public files, and one required check that is red on anything short of
success. The goal is to write them once, show each one can fail, and let
every repository adopt them with a single SHA bump instead of copying YAML.

## Why use it

- **Each check has a planted failure.** A planted bad input must turn the
  check red, run by [plant](https://github.com/pulseengine/plant) on
  every pull request. See the controls in [`ci-controls.toml`](ci-controls.toml)
  and the CI workflow [`ci.yml`](.github/workflows/ci.yml).
- **One required check that fails closed.** `required / verdict` is red on
  any failure or cancellation, a skip of a job its classifier selected or
  marked never-skip, or a job missing from `needs`. Run
  `jig verdict --self-test` to check, and read the rules with
  `jig docs verdict`.
- **Signed releases.** Since v0.1.9, each release has cosign-signed
  checksums, build provenance attestations, an SBOM and a WebAssembly
  build. The quick start below checks the signature before it runs
  anything.

## Quick start

Download a release, verify it, and run a check on your repository (shown for
Apple silicon; releases also carry `x86_64-unknown-linux-musl` and
`aarch64-unknown-linux-musl` builds):

```sh
V=v0.1.9 T=aarch64-apple-darwin
for f in jig-$V-$T.tar.gz SHA256SUMS.txt SHA256SUMS.txt.cosign.bundle; do
  curl -fsSLO https://github.com/pulseengine/jig/releases/download/$V/$f
done
cosign verify-blob --bundle SHA256SUMS.txt.cosign.bundle \
  --certificate-identity https://github.com/pulseengine/jig/.github/workflows/release.yml@refs/tags/$V \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com SHA256SUMS.txt
shasum -a 256 --ignore-missing -c SHA256SUMS.txt && tar xzf jig-$V-$T.tar.gz
./jig pins /path/to/your/repo        # every action pinned to a SHA?
./jig lockfiles /path/to/your/repo   # every Cargo workspace locked?
```

To see what this reports on real repositories, look at the
[replays on relay, gale and pulseengine.eu](docs/replays/). To call the
workflows from your own CI, follow [docs/adopting.md](docs/adopting.md).

## Status

jig is pre-1.0. It will reach 1.0 once every pulseengine repository with CI
uses it.

| Part | State |
|---|---|
| `baseline.yml`, `required.yml` (guard, pins, supply, names, verdict) | works; warte and relay call both in shadow mode (recorded, not yet required) |
| `jig pins`, `caller`, `lockfiles`, `names`, `verdict` | works, released |
| `jig cli-help`, `jig release-notes` | works, on main, not yet released |
| `jig confined` (runner confinement probe) | prototype, inert until a confined runner is online |
| `jig.wasm` under wasmtime and kiln | works in CI; kiln runs are advisory |

## Where to find more

- [docs/adopting.md](docs/adopting.md): calling the workflows, every input, local use.
- `jig docs`: the reference for each check, built into the binary.
- [docs/design.md](docs/design.md): interface, checks, rollout.
- [docs/releasing.md](docs/releasing.md): how releases are cut and verified.
- [artifacts/](artifacts/): hazard analysis and requirements (rivet).
- [CHANGELOG.md](CHANGELOG.md).

## Contributing and licence

Issues and pull requests are welcome. Apache-2.0, see [LICENSE](LICENSE).
