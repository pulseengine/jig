# Releasing jig

jig cuts signed releases (owner decision, 2026-11-21) so that varve can carry
it in the pulseengine layer and callers can run a binary whose digest they
pinned.

1. Bump `version` in Cargo.toml and write `docs/release-notes/v<version>.md`
   in the fleet shape (`jig docs release-notes`; `docs/release-notes/v0.1.9.md`
   is an example). CI runs `jig release-notes` on it, so the bump PR is red
   on bad notes. Merge through the queue, and wait for main CI to succeed on
   the merge commit.
2. Tag that commit with a signed, annotated `v<version>` tag and push the tag.
   `.github/workflows/release.yml` builds the three archives, the
   wasm32-wasip2 component (checked under wasmtime against native jig first,
   REQ-030), the SBOM and the docs archive, checks the notes file with the
   jig it built (REQ-032; no file or a red check stops the release before
   anything is signed), signs SHA256SUMS.txt keyless with
   cosign and attests the archives and the component. It refuses a tag that
   does not name the Cargo.toml version, a tagged commit that is not on main,
   files that differ from SHA256SUMS.txt in content or name, and a tag that
   already has a release (REQ-037).
   If the last job stops while it uploads, for example at its time limit, a
   draft release can stay behind, and "Re-run failed jobs" then stops with
   "already exists". Look at it first: delete it only if it is a draft with
   exactly this tag, then rerun.
3. Verify the release from outside the workflow:
   `cosign verify-blob --certificate-identity
   'https://github.com/pulseengine/jig/.github/workflows/release.yml@refs/tags/v<version>'
   --certificate-oidc-issuer https://token.actions.githubusercontent.com
   --bundle SHA256SUMS.txt.cosign.bundle SHA256SUMS.txt`.
   Then `sha256sum -c --ignore-missing SHA256SUMS.txt`, `gh attestation verify`
   on the x86_64 musl archive and on `jig-v<version>-wasm32-wasip2.wasm`, and
   `wasmtime run jig-v<version>-wasm32-wasip2.wasm --version`.
4. In a follow-up PR, record the verified x86_64-unknown-linux-musl digest as
   `JIG_VERSION` / `JIG_SHA256` in baseline.yml, required.yml and action.yml.
   Callers pin the merge commit of that PR, not the tag: it is the first
   commit whose workflows can fetch the released binary.
5. Ask the varve session to ingest the release into the pulseengine layer.

The version stays below 1.0 until every pulseengine repository with CI calls
jig in enforce mode (REQ-020).
