#!/usr/bin/env bash
set -eo pipefail
set -euo pipefail
git rev-parse --verify --quiet refs/remotes/origin/main > /dev/null \
  || { echo "origin/main is not in this checkout (fetch-depth: 0 missing?)"; exit 1; }
git merge-base --is-ancestor HEAD refs/remotes/origin/main \
  || { echo "tagged commit $(git rev-parse HEAD) is not on main"; exit 1; }
