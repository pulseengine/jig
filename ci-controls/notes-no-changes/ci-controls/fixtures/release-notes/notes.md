# demo v1.2.3

v1.2.3 makes demo start faster on large inputs. The table compares the same input on both versions (demo run 123456789):

| input | demo 1.2.2 | demo 1.2.3 |
|---|---|---|
| 4 MB fixture, x86_64 Linux | 6.8 s | 0.1 s |

This is a patch release cut from main; it claims no new requirement as verified.

## What changed
- **Startup:** the parser no longer copies its buffer per item.
- **Docs:** the README lists the supported inputs.

Verify the checksums with the exact identity:

```
cosign verify-blob --bundle SHA256SUMS.txt.cosign.bundle \
  --certificate-identity 'https://github.com/pulseengine/demo/.github/workflows/release.yml@refs/tags/v1.2.3' \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS.txt
```

## Known limitations
- Inputs above 8 MiB are refused.

## Falsification statement
This release is wrong if:
- `demo --version` prints anything other than `demo 1.2.3`;
- startup on the 4 MB fixture takes more than 1.0 s (median of 5) on an x86_64 Linux runner.
