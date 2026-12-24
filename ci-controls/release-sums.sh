#!/usr/bin/env bash
set -eo pipefail
set -euo pipefail
cd release-assets
sha256sum -c --strict SHA256SUMS.txt
listed=$(sed 's/^[0-9a-f]* [ *]//' SHA256SUMS.txt | LC_ALL=C sort)
present=$(find . ! -type d ! -path ./SHA256SUMS.txt ! -path ./SHA256SUMS.txt.cosign.bundle \
  ! -path ./SHA256SUMS.txt.sig ! -path ./SHA256SUMS.txt.pem | LC_ALL=C sort)
test -n "$listed"
[ "$listed" = "$present" ] || {
  echo "release-assets and SHA256SUMS.txt name different files (< listed, > present):"
  diff <(echo "$listed") <(echo "$present") || true
  exit 1
}
