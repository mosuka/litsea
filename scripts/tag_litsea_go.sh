#!/usr/bin/env bash
#
# Releases the Go module of litsea-go (#369): pushes the tag
# litsea-go/v<version> at the commit checked out, which the go command reads
# as the version of the module github.com/mosuka/litsea/litsea-go, then asks
# the Go module proxy for that version, so that it is there for users.
#
# Usage:
#   scripts/tag_litsea_go.sh <version>
#
# Example:
#   scripts/tag_litsea_go.sh v1.2.3
#
# <version> is that of the release, with or without its v, and must be the
# ModuleVersion of litsea-go/version.go, which scripts/bump_up_version.sh
# writes. A tag that is there already at the same commit is left as it is, so
# that a release can run again; at another commit, it is an error, as a
# version of a Go module may not change.
#
# The tag is pushed alone, by its commit: no tag is made in the checkout, and
# no name of a committer is needed. A tag pushed with the GITHUB_TOKEN of a
# workflow starts no workflow, and release.yml runs on tags v*.*.* alone.
#
# Environment:
#   LITSEA_GO_REMOTE  The remote the tag is pushed to. Default: origin.
#   LITSEA_GO_PROXY   The Go module proxy asked for the version, or empty to
#                     ask none. Default: https://proxy.golang.org.
#
# Needs git and curl.

set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: $(basename "$0") <version>" >&2
  exit 1
fi
version="${1#v}"
remote="${LITSEA_GO_REMOTE:-origin}"
proxy="${LITSEA_GO_PROXY-https://proxy.golang.org}"
module=github.com/mosuka/litsea/litsea-go
tag="litsea-go/v$version"

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# The version of the sources.
module_version="$(sed -n 's/^const ModuleVersion = "\(.*\)"$/\1/p' litsea-go/version.go)"
if [ "$module_version" != "$version" ]; then
  echo "error: litsea-go/version.go has the version $module_version, not $version" >&2
  exit 1
fi

commit="$(git rev-parse HEAD)"
# The commit of the tag on the remote, if it is there: that of the tag
# itself for a lightweight tag, after ^{} for an annotated one.
there="$(git ls-remote --tags "$remote" "refs/tags/$tag" "refs/tags/$tag^{}" |
  awk '{ commit = $1 } END { print commit }')"
if [ -z "$there" ]; then
  git push "$remote" "$commit:refs/tags/$tag"
  echo "--- the tag $tag is at $commit ---"
elif [ "$there" = "$commit" ]; then
  echo "--- the tag $tag is at $commit already ---"
else
  echo "error: the tag $tag is at $there, not $commit" >&2
  exit 1
fi

if [ -z "$proxy" ]; then
  exit 0
fi
# The proxy fetches a version the first time it is asked for. It is asked
# every 30 seconds, for ten minutes.
for attempt in $(seq 1 20); do
  if info="$(curl -fsS "$proxy/$module/@v/v$version.info" 2> /dev/null)"; then
    echo "$info"
    echo "--- $proxy has $module v$version ---"
    exit 0
  fi
  echo "$proxy does not have $module v$version yet (attempt $attempt)"
  sleep 30
done
echo "error: $proxy did not have $module v$version after ten minutes" >&2
exit 1
