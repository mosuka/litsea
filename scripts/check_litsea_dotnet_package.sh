#!/usr/bin/env bash
#
# Checks that a .NET program uses the package Litsea as the documentation
# says: the package is made with the library of the C API of one target, or
# is one already made, a project of its own adds it, and the example
# (litsea-dotnet/examples/Segment) runs with a model of the repository (#367).
#
# Usage:
#   scripts/check_litsea_dotnet_package.sh <library> <target>
#
# Examples:
#   scripts/check_litsea_dotnet_package.sh \
#     target/capi/dist/litsea-c-x86_64-unknown-linux-gnu-1.2.3.zip \
#     x86_64-unknown-linux-gnu
#   scripts/check_litsea_dotnet_package.sh target/capi/stage-dotnet x86_64-unknown-linux-gnu
#   scripts/check_litsea_dotnet_package.sh packages/nuget/Litsea.1.2.3.nupkg x86_64-unknown-linux-gnu
#
# <library> is an archive of a release, which scripts/build_litsea_c_archive.sh
# wrote for the system this machine runs and which is extracted, or a
# directory the library is installed in, with the files of an archive
# (scripts/test_litsea_dotnet.sh passes the one of the tests): the package is
# made with that library alone. Or it is a package already made (.nupkg),
# the one a release publishes (scripts/package_litsea_native.sh), which must
# have the library of the target among those of the other targets: it is
# checked as it is, and not made again.
#
# The package has the library in runtimes/<rid>/native/, and the program is
# run with nothing set: .NET finds the library there. It is then published
# for the runtime of the target, which puts the library next to the program,
# and run from there. Then the program runs twice with LITSEA_LIBRARY_FILE:
# with a file that is not there it must fail and name the file, and with the
# library it must run.
#
# Needs the .NET SDK and runtime of LITSEA_DOTNET_FRAMEWORK, or a later SDK
# with that runtime, Python 3 to read the zip files, and nuget.org, for the
# packs of .NET that publishing for a runtime may need. Runs from anywhere in
# the repository, on Linux, on macOS and on Windows (Git Bash).
#
# Environment:
#   DOTNET                   The dotnet command. Default: dotnet.
#   LITSEA_DOTNET_FRAMEWORK  The .NET that the program is built for and runs
#                            on, such as net11.0. Default: net10.0, the oldest
#                            one supported.

set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "Usage: $(basename "$0") <library> <target>" >&2
  exit 1
fi
archive=$1
target=$2
dotnet="${DOTNET:-dotnet}"
framework="${LITSEA_DOTNET_FRAMEWORK:-net10.0}"

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

if [ ! -f "$archive" ] && [ ! -d "$archive" ]; then
  echo "error: $archive is neither an archive, a directory nor a package" >&2
  exit 1
fi

# The runtime identifier of the target, and where its library is in an
# archive.
case "$target" in
  x86_64-unknown-linux-gnu) rid=linux-x64 file=lib/liblitsea.so ;;
  aarch64-unknown-linux-gnu) rid=linux-arm64 file=lib/liblitsea.so ;;
  x86_64-apple-darwin) rid=osx-x64 file=lib/liblitsea.dylib ;;
  aarch64-apple-darwin) rid=osx-arm64 file=lib/liblitsea.dylib ;;
  x86_64-pc-windows-msvc) rid=win-x64 file=bin/litsea.dll ;;
  aarch64-pc-windows-msvc) rid=win-arm64 file=bin/litsea.dll ;;
  *)
    echo "error: the package has no library for $target" >&2
    exit 1
    ;;
esac

# The first of python3 and python that runs as Python 3: on Windows, python3
# can be a stub that is found and runs nothing.
python=""
for candidate in python3 python; do
  if "$candidate" -c 'import sys; sys.exit(sys.version_info[0] != 3)' > /dev/null 2>&1; then
    python=$candidate
    break
  fi
done
if [ -z "$python" ]; then
  echo "error: Python 3 is needed to read the zip files" >&2
  exit 1
fi

# The path is read before the directory changes: it may be relative.
if [ -d "$archive" ]; then
  archive="$(cd "$archive" && (pwd -W 2>/dev/null || pwd))"
else
  archive="$(cd "$(dirname "$archive")" && (pwd -W 2>/dev/null || pwd))/$(basename "$archive")"
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."
# A path the native tools of Windows read too (D:/a/... and not /d/a/...).
root="$(pwd -W 2>/dev/null || pwd)"
work="$root/target/capi/dotnet-package-check"
model="$root/models/japanese_pos.model"
rm -rf "$work"
mkdir -p "$work/extracted" "$work/runtimes/$rid/native" "$work/feed" "$work/app"

built=false
if [ -d "$archive" ]; then
  name="$(basename "$archive")"
  prefix="$archive"
elif [[ "$archive" == *.nupkg ]]; then
  # A package is a zip, which has the library at runtimes/<rid>/native/.
  built=true
  name="$(basename "$archive" .nupkg)"
  prefix="$work/extracted/$name"
  file="runtimes/$rid/native/$(basename "$file")"
  "$python" - "$archive" "$prefix" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON
else
  name="$(basename "$archive" .zip)"
  prefix="$work/extracted/$name"
  "$python" - "$archive" "$work/extracted" <<'PYTHON'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    archive.extractall(sys.argv[2])
PYTHON
fi
if [ ! -f "$prefix/$file" ]; then
  echo "error: $prefix has no $file" >&2
  exit 1
fi

# ── The package ─────────────────────────────────────────────────────────────
if [ "$built" = true ]; then
  # The package as it is, in the local feed.
  cp "$archive" "$work/feed/"
  package="$(basename "$archive")"
else
  # Made with the library of the target alone.
  cp "$prefix/$file" "$work/runtimes/$rid/native/"
  "$dotnet" pack litsea-dotnet/src/Litsea/Litsea.csproj -c Release -o "$work/feed" \
    -p:LitseaRuntimesDir="$work/runtimes" > "$work/pack.log" 2>&1 || {
    cat "$work/pack.log"
    echo "error: dotnet pack failed" >&2
    exit 1
  }
  package="$(cd "$work/feed" && ls Litsea.*.nupkg | grep -v '\.symbols\.' | head -1)"
fi
version="${package#Litsea.}"
version="${version%.nupkg}"
if [ -z "$package" ] || { [ "$built" = false ] && [ ! -f "$work/feed/Litsea.$version.snupkg" ]; }; then
  ls -la "$work/feed"
  echo "error: there is no package, or no symbol package" >&2
  exit 1
fi

# The files of the package: the assembly with its documentation, the README,
# and the library of the target; a package made here has no other library,
# and the other libraries of one already made are libraries of runtimes.
"$python" - "$work/feed/$package" "$rid" "$(basename "$file")" "$built" <<'PYTHON'
import re
import sys
import zipfile

package, rid, library, built = sys.argv[1:]
with zipfile.ZipFile(package) as nupkg:
    names = sorted(n for n in nupkg.namelist() if not n.endswith("/"))
print("\n".join(f"  {n}" for n in names))
mine = f"runtimes/{rid}/native/{library}"
needed = {"lib/net10.0/Litsea.DotNet.dll", "lib/net10.0/Litsea.DotNet.xml", "README.md", mine}
missing = needed - set(names)
if built == "true":
    others = [n for n in names if n.startswith("runtimes/") and not re.fullmatch(r"runtimes/[a-z0-9-]+/native/[^/]+", n)]
else:
    others = [n for n in names if n.startswith("runtimes/") and n != mine]
if missing or others:
    sys.exit(f"error: the package lacks {sorted(missing)} or has other files in runtimes/: {others}")
PYTHON
echo "--- $name: the package Litsea $version has the library for $rid ---"

# ── A program of its own ────────────────────────────────────────────────────
# A project with nothing of this repository: an empty Directory.Build.props
# stops MSBuild from reading those of the directories above, and the packages
# go to a cache of their own. Litsea comes from the local feed alone; the
# packs of .NET that publishing for a runtime needs come from nuget.org.
cat > "$work/Directory.Build.props" <<'XML'
<Project />
XML
cat > "$work/app/nuget.config" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<configuration>
  <packageSources>
    <clear />
    <add key="local" value="../feed" />
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
  </packageSources>
  <packageSourceMapping>
    <packageSource key="local">
      <package pattern="Litsea" />
    </packageSource>
    <packageSource key="nuget.org">
      <package pattern="Microsoft.*" />
      <package pattern="runtime.*" />
    </packageSource>
  </packageSourceMapping>
</configuration>
XML
cat > "$work/app/Segment.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>$framework</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Litsea" Version="$version" />
  </ItemGroup>
</Project>
XML
cp litsea-dotnet/examples/Segment/Program.cs "$work/app/"
export NUGET_PACKAGES="$work/packages"
"$dotnet" build "$work/app/Segment.csproj" -c Release -o "$work/app/out" > "$work/build.log" 2>&1 || {
  cat "$work/build.log"
  echo "error: the program did not build with the package" >&2
  exit 1
}
program="$work/app/out/Segment.dll"

# Runs the command given (the variables, then the program), and checks what
# it prints: the tokens of the text, each with where it is in the string and
# its tag.
expected="$(printf '0-2\tこれ\tPRON\n2-3\tは\tADP\n3-6\tテスト\tNOUN\n6-8\tです\tAUX\n8-9\t。\tPUNCT')"
run_program() {
  local printed
  printed="$("$@" "$model" これはテストです。 | tr -d '\r')"
  echo "$printed"
  if [ "$printed" != "$expected" ]; then
    echo "error: the program did not print the tokens of これはテストです。 with their tags" >&2
    exit 1
  fi
}
run_program env -u LITSEA_LIBRARY_FILE -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$dotnet" "$program"
echo "--- $name: a program for $framework added the package and ran ---"

# Published for the runtime of the target, the program has the library next
# to it, in one directory with the assembly of the package. On Windows,
# whose file names ignore case, an assembly Litsea.dll would be the file of
# the library litsea.dll there.
published="$work/app/published"
"$dotnet" publish "$work/app/Segment.csproj" -c Release -r "$rid" --self-contained false -o "$published" > "$work/publish.log" 2>&1 || {
  cat "$work/publish.log"
  echo "error: the program was not published for $rid" >&2
  exit 1
}
if [ ! -f "$published/$(basename "$file")" ]; then
  ls -la "$published"
  echo "error: the published program has no $(basename "$file") next to it" >&2
  exit 1
fi
executable="$published/Segment"
[ -f "$executable.exe" ] && executable="$executable.exe"
run_program env -u LITSEA_LIBRARY_FILE -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$executable"
echo "--- $name: the program published for $rid ran ---"

# LITSEA_LIBRARY_FILE names the library to load instead of that of the
# package: a file that is not there is an error that names it, and the
# library of the archive runs.
missing="$work/no-such-library"
if failed="$(env LITSEA_LIBRARY_FILE="$missing" "$dotnet" "$program" "$model" これはテストです。 2>&1)"; then
  echo "$failed"
  echo "error: the program ran with LITSEA_LIBRARY_FILE naming a file that is not there" >&2
  exit 1
fi
if ! grep -q "no-such-library" <<< "$failed"; then
  echo "$failed"
  echo "error: the failure does not name the file of LITSEA_LIBRARY_FILE" >&2
  exit 1
fi
run_program env LITSEA_LIBRARY_FILE="$prefix/$file" "$dotnet" "$program"
echo "--- $name: LITSEA_LIBRARY_FILE chooses the library ---"
