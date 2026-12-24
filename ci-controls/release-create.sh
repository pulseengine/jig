#!/usr/bin/env bash
set -eo pipefail
set -euo pipefail
notes="docs/release-notes/${VERSION}.md"
# Never overwrite published assets: to re-run, delete the release.
if out=$(gh release view "$VERSION" 2>&1); then
  echo "release $VERSION already exists; delete it before re-running" >&2
  exit 1
fi
# Any other failure than "not found" says nothing about the release.
case "$out" in
  *"release not found"*) ;;
  *) echo "cannot tell whether release $VERSION exists: $out" >&2; exit 1 ;;
esac
gh release create "$VERSION" --verify-tag --title "jig $VERSION" \
  --notes-file "$notes" --prerelease release-assets/*
