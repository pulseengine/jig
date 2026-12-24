#!/usr/bin/env bash
# Runs one of release.yml's refusals on a local fixture. Nothing leaves this
# machine: "on-main" uses a throwaway repository, "create" a stand-in for gh.
#   on-main   release-on-main.sh in a repository whose HEAD is where
#             fixtures/release/tag-is says: on-main or beside-main
#   create    release-create.sh; fixtures/release/published says yes, no or
#             unknown (GitHub does not answer)
set -euo pipefail
# A caller's GIT_DIR (a git hook sets it) would redirect every git below.
unset $(git rev-parse --local-env-vars)
here=$(cd "$(dirname "$0")" && pwd)
# A few small files stay in the temporary folder; the system clears it.
t=$(mktemp -d)
case "${1:-}" in
  on-main)
    where=$(cat "$here/fixtures/release/tag-is")
    g() { git -C "$t" -c user.name=fixture -c user.email=fixture@example.com -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"; }
    g init -q
    g commit -q --allow-empty -m first
    first=$(g rev-parse HEAD)
    g commit -q --allow-empty -m second
    g update-ref refs/remotes/origin/main HEAD
    g checkout -q --detach "$first"
    case "$where" in
      on-main) ;;
      beside-main) g commit -q --allow-empty -m "not on main" ;;
      *) echo "tag-is: '$where' is neither on-main nor beside-main"; exit 2 ;;
    esac
    (cd "$t" && bash "$here/release-on-main.sh")
    ;;
  create)
    cp -R "$here/fixtures/release/." "$t/"
    # The stand-in must be the gh that runs, and no login may be in reach.
    export PATH="$t/bin:/usr/bin:/bin" HOME="$t" GH_CONFIG_DIR="$t" VERSION=v0.0.0
    unset GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN GH_REPO GH_HOST
    [ "$(command -v gh)" = "$t/bin/gh" ] || { echo "the stand-in gh is not first on PATH"; exit 2; }
    (cd "$t" && bash "$here/release-create.sh")
    ;;
  *) echo "usage: release-try.sh on-main|create"; exit 2 ;;
esac
