#!/usr/bin/env bash
#
# Signs the jars of litsea-java that scripts/package_litsea_native.sh made
# and the AAR of litsea-android that scripts/package_litsea_android.sh made,
# and uploads them, in one bundle, to Maven Central through the Publisher API
# of the Central Portal (#369, #393). The files are those that release.yml
# checked: nothing is built again.
#
# Usage:
#   scripts/publish_litsea_java.sh <dir> <version> AUTOMATIC|USER_MANAGED [drop]
#   scripts/publish_litsea_java.sh <dir> <version> bundle <bundle zip>
#
# Examples:
#   scripts/publish_litsea_java.sh packages/maven 1.2.3 AUTOMATIC
#   scripts/publish_litsea_java.sh packages/maven 1.2.3 USER_MANAGED drop
#   scripts/publish_litsea_java.sh packages/maven 1.2.3 bundle bundle.zip
#
# <dir> has litsea-<version>.jar, -sources.jar, -javadoc.jar and .pom, and
# litsea-android-<version>.aar, -sources.jar, -javadoc.jar and .pom. The third
# argument is:
#
#   AUTOMATIC     A release: the Central Portal publishes the deployment once
#                 it is validated, and the script waits until it is published.
#   USER_MANAGED  A try: the deployment waits to be published, and the script
#                 waits until it is validated. With `drop`, it is then dropped
#                 (removed without being published), which a try of the
#                 release workflow does; a deployment that failed its
#                 validation is dropped too, and the script fails.
#   bundle        The bundle alone, written to <bundle zip>, and nothing is
#                 uploaded: to see what would be.
#
# What Maven Central has already of a version is not uploaded again, so that a
# release can run again.
#
# Environment:
#   MAVEN_CENTRAL_USERNAME, MAVEN_CENTRAL_PASSWORD  The user token of the
#                        Central Portal (not for `bundle`).
#   MAVEN_GPG_PASSPHRASE The passphrase of the key that signs, which gpg has
#                        (the workflow imports MAVEN_GPG_PRIVATE_KEY).
#   LITSEA_JAVA_CENTRAL  The address of the Central Portal. Default:
#                        https://central.sonatype.com.
#
# Needs gpg, curl, jq and Python 3.

set -euo pipefail

usage() {
  echo "Usage: $(basename "$0") <dir> <version> AUTOMATIC|USER_MANAGED [drop]" >&2
  echo "       $(basename "$0") <dir> <version> bundle <bundle zip>" >&2
  exit 1
}
[ "$#" -ge 3 ] && [ "$#" -le 4 ] || usage
directory=$1
version=$2
publishing=$3
fourth=${4:-}
central="${LITSEA_JAVA_CENTRAL:-https://central.sonatype.com}"
case "$publishing" in
  AUTOMATIC | USER_MANAGED)
    case "$fourth" in "" | drop) ;; *) usage ;; esac
    variables=(MAVEN_CENTRAL_USERNAME MAVEN_CENTRAL_PASSWORD MAVEN_GPG_PASSPHRASE)
    ;;
  bundle)
    [ -n "$fourth" ] || usage
    variables=(MAVEN_GPG_PASSPHRASE)
    ;;
  *)
    echo "error: the third argument is $publishing, not AUTOMATIC, USER_MANAGED or bundle" >&2
    exit 1
    ;;
esac
for variable in "${variables[@]}"; do
  if [ -z "${!variable:-}" ]; then
    echo "error: $variable is not set" >&2
    exit 1
  fi
done

# The version without the v of a tag.
version="${version#v}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# The files to upload, in the layout of a Maven repository.
files=()
for artifact in litsea:jar litsea-android:aar; do
  name="${artifact%:*}"
  path="io/github/mosuka/$name/$version"
  for suffix in .pom ".${artifact#*:}" -sources.jar -javadoc.jar; do
    if [ ! -f "$directory/$name-$version$suffix" ]; then
      ls -la "$directory" >&2 || true
      echo "error: $directory has no $name-$version$suffix" >&2
      exit 1
    fi
  done
  # The pom is that of the version: a tag of another version would publish
  # the files under a name they are not.
  if ! grep -q "^  <version>$version</version>\$" "$directory/$name-$version.pom"; then
    echo "error: $name-$version.pom is not the pom of the version $version" >&2
    exit 1
  fi
  # What Maven Central serves is not uploaded again.
  if [ "$publishing" != bundle ] &&
    curl -fsS -o /dev/null "https://repo1.maven.org/maven2/$path/$name-$version.pom" 2> /dev/null; then
    echo "--- Maven Central has io.github.mosuka:$name:$version already ---"
    continue
  fi
  mkdir -p "$work/bundle/$path"
  for suffix in .pom ".${artifact#*:}" -sources.jar -javadoc.jar; do
    cp "$directory/$name-$version$suffix" "$work/bundle/$path/"
    files+=("$path/$name-$version$suffix")
  done
done
if [ "${#files[@]}" -eq 0 ]; then
  echo "--- nothing is uploaded ---"
  exit 0
fi

# The signature and the checksums of each file, which Maven Central asks for.
for file in "${files[@]}"; do
  gpg --batch --yes --pinentry-mode loopback --passphrase-fd 0 --armor --detach-sign \
    --output "$work/bundle/$file.asc" "$work/bundle/$file" <<< "$MAVEN_GPG_PASSPHRASE"
  gpg --batch --verify "$work/bundle/$file.asc" "$work/bundle/$file" 2> /dev/null
done
python3 - "$work/bundle.zip" "$work/bundle" <<'PYTHON'
import hashlib
import pathlib
import sys
import zipfile

archive, root = (pathlib.Path(a) for a in sys.argv[1:])
for file in sorted(root.rglob("*")):
    if file.is_dir() or file.suffix in {".asc", ".md5", ".sha1"}:
        continue
    data = file.read_bytes()
    pathlib.Path(f"{file}.md5").write_text(hashlib.md5(data).hexdigest())
    pathlib.Path(f"{file}.sha1").write_text(hashlib.sha1(data).hexdigest())
with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
    for file in sorted(root.rglob("*")):
        if file.is_dir():
            continue
        bundle.write(file, file.relative_to(root).as_posix())
        print(f"  {file.relative_to(root).as_posix()}")
PYTHON

if [ "$publishing" = bundle ]; then
  cp "$work/bundle.zip" "$fourth"
  echo "--- the bundle of $version is $fourth: nothing is uploaded ---"
  exit 0
fi
drop=$fourth

# The token in a header file, so that it is in no command line.
token="$(printf '%s:%s' "$MAVEN_CENTRAL_USERNAME" "$MAVEN_CENTRAL_PASSWORD" | base64 | tr -d '\n')"
printf 'Authorization: Bearer %s\n' "$token" > "$work/header"
unset token

deployment="$(curl -fsS --retry 3 -X POST -H @"$work/header" \
  -F "bundle=@$work/bundle.zip" \
  "$central/api/v1/publisher/upload?name=litsea-$version&publishingType=$publishing")"
echo "--- uploaded: the deployment $deployment ($publishing) ---"

# The Central Portal validates the bundle, then publishes it (AUTOMATIC), or
# waits (USER_MANAGED). It is asked every 20 seconds, for an hour: publishing
# can take half an hour.
wanted=VALIDATED
[ "$publishing" = AUTOMATIC ] && wanted=PUBLISHED
state=""
for attempt in $(seq 1 180); do
  status="$(curl -fsS --retry 3 -X POST -H @"$work/header" \
    "$central/api/v1/publisher/status?id=$deployment")"
  state="$(jq -r '.deploymentState' <<< "$status")"
  echo "the deployment is $state (attempt $attempt)"
  if [ "$state" = FAILED ]; then
    jq '.errors' <<< "$status"
    # A try leaves nothing on the Central Portal, a failed deployment no
    # more than a validated one.
    if [ "$drop" = drop ]; then
      if curl -fsS --retry 3 -X DELETE -H @"$work/header" \
        "$central/api/v1/publisher/deployment/$deployment"; then
        echo "--- the deployment $deployment failed, and was dropped ---"
      else
        echo "warning: the deployment $deployment failed, and could not be dropped" >&2
      fi
    fi
    echo "error: the Central Portal did not validate the deployment $deployment" >&2
    exit 1
  fi
  [ "$state" = "$wanted" ] && break
  sleep 20
done
if [ "$state" != "$wanted" ]; then
  echo "error: the deployment $deployment is $state after an hour, not $wanted" >&2
  exit 1
fi

if [ "$drop" = drop ]; then
  curl -fsS --retry 3 -X DELETE -H @"$work/header" \
    "$central/api/v1/publisher/deployment/$deployment"
  echo "--- the deployment $deployment was validated, and dropped ---"
else
  echo "--- the deployment $deployment is $state ---"
fi
