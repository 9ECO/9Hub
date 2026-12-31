#!/usr/bin/env bash
# Publish the packages built by build.mjs. Versions already on npm are skipped, so it is
# safe to run again after a failure. The platform packages go first: `9hub` depends on them.
#
#   packaging/npm/publish.sh npm-out [extra npm publish options, e.g. --dry-run]
set -euo pipefail
out="${1:?usage: publish.sh <folder> [npm publish options]}"
shift
cd "$out"
version="$(node -p 'require("./9hub/package.json").version')"
tag=latest
case "$version" in *-*) tag=next ;; esac
for name in 9hub-*-* 9hub; do
  if [ "$(npm view "$name@$version" version 2>/dev/null || true)" = "$version" ]; then
    echo "$name@$version is already published"
    continue
  fi
  npm publish "./$name" --access public --tag "$tag" "$@"
done
