#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Tool folders this gate used to append later, once, before any build.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}

require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    [ "$target" = "$1" ] && return 0
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint java javac javadoc nm node perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
# The wheel step needs both; a missing one fails here, so the wheel step always runs.
python3 -c 'import setuptools, wheel' >/dev/null 2>&1 || fail "required Python modules setuptools and wheel are missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
require_tool aarch64-linux-gnu-gcc
if command -v qemu-aarch64 >/dev/null 2>&1; then
  QEMU=qemu-aarch64
else
  require_tool qemu-aarch64-static
  QEMU=qemu-aarch64-static
fi
# After the checks above: their regression tests give the gate fake tools only for those.
for tool in fpm gfortran cobc; do
  require_tool "$tool"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write

step "workflow actions are pinned by full commit hash"
for workflow in .github/workflows/*.yml; do
  [ -e "$workflow" ] || continue
  line_number=0
  while IFS= read -r line || [ -n "$line" ]; do
    line_number=$((line_number + 1))
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]]+[[:space:]]*$ ]]; then
        fail "workflow action must be pinned by full commit hash with a tag comment: $workflow:$line_number: $line"
      fi
    fi
  done < "$workflow"
done

step "workflow action pins: full sha, and the publish action names a real commit"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "third-party licence texts: NOTICE is generated and current"
python3 -I tools/third_party_notices.py --check

step "npm.yml: npm-v tag publishes from environment npm, a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml: py-v trigger, publish job, id-token only in publish"
python3 -I - <<'PY'
import re
from pathlib import Path


def fail(message):
    raise SystemExit(f"gate: ERROR: wheels.yml: {message}")


text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()
triggers = re.findall(r'^\s*-\s*"([^"]+)"\s*$', text, re.M)
if triggers != ["py-v*"]:
    fail(f"tag trigger must be exactly py-v*, found {triggers}")
if not re.search(r"^  workflow_dispatch:\s*$", text, re.M):
    fail("workflow_dispatch trigger missing")
jobs = {}
current = None
in_jobs = False
for line in lines:
    if re.match(r"^\S", line):
        in_jobs = line == "jobs:"
        current = None
        continue
    if not in_jobs:
        continue
    match = re.fullmatch(r"  ([A-Za-z][\w-]*):", line)
    if match:
        current = match.group(1)
        jobs[current] = []
    elif current is not None:
        jobs[current].append(line)
if "publish" not in jobs:
    fail("job publish is missing")
publish = "\n".join(jobs["publish"])
def only_extra(body):
    names = re.findall(r"^\s+name:\s*((?:extra-|wheels-).*?)\s*$", "\n".join(body), re.M)
    return bool(names) and all(n.startswith("extra-") for n in names)
build_jobs = [name for name in jobs if name != "publish" and not only_extra(jobs[name])]
if not build_jobs:
    fail("no build job")
needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
needed = [n.strip() for n in needs.group(1).strip("[]").split(",")] if needs else []
if any(name not in needed for name in build_jobs):
    fail("publish must need the build jobs")
if "refs/tags/py-v" not in publish:
    fail("publish must run only on refs/tags/py-v")
if not re.search(r"^      name: pypi\s*$", publish, re.M) or "url: https://pypi.org/p/pyrmathdiamond" not in publish:
    fail("publish environment must be pypi with url https://pypi.org/p/pyrmathdiamond")
if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
    fail("publish must use pypa/gh-action-pypi-publish with packages-dir dist")
if "pyproject.toml" not in publish or "does not match tag" not in publish:
    fail("publish must check the version against the tag")
if "pyrmathdiamond-*" not in publish:
    fail("publish must check that dist files start with pyrmathdiamond-")
for name, body in jobs.items():
    if name != "publish" and any("id-token" in line for line in body):
        fail(f"only publish may have id-token (found in {name})")
if "id-token: write" not in publish:
    fail("publish must have id-token: write")
PY

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: release files: {message}")


citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        require(key not in fields, f"duplicate CITATION.cff field {key}")
        fields[key] = value
    owner = re.fullmatch(r'\s*(?:-\s+)?(orcid|doi|date-released):\s*(.*?)\s*', line)
    if owner:
        require(owner[2] == '""', f"CITATION.cff {owner[1]} must be absent or empty")

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff must have a title")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(zenodo.get("title") == title, "release titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f"Zenodo {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), "Zenodo must have creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "Zenodo creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list that tests read (release checklist, crates.io package).
EXTRA = (
    "docs/guide/", "docs/sverif/report.md", "spec/", "tools/lint/check_fn_docs.py", "PLAN.md", "docs/c-api.md",
    "docs/excel.md", "docs/go.md", "docs/matlab.md", "docs/python.md", "docs/validation-report.json", "docs/wasm.md",
)
ALLOWED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: crates.io package: {message}")


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"], capture_output=True, text=True
)
require(run.returncode == 0, f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (
        path in ALLOWED
        or path.startswith(("src/", "tests/", "examples/"))
        or any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)
    )
    require(allowed, f"path not allowed in the package: {path}")
for path in REQUIRED:
    require(path in paths, f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests run from the unpacked package with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

repo = Path.cwd()
target_dir = repo / "target" / "package-test"
tmp = Path(tempfile.mkdtemp(prefix="diamond-package-test-"))
try:
    for old in glob.glob(str(repo / "target" / "package" / "ricemath-diamond-*.crate")):
        os.remove(old)
    pack = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"], capture_output=True, text=True
    )
    if pack.returncode != 0:
        sys.exit(f"gate: ERROR: cargo package failed: {pack.stderr.strip()}")
    crates = glob.glob(str(repo / "target" / "package" / "ricemath-diamond-*.crate"))
    if len(crates) != 1:
        sys.exit(f"gate: ERROR: expected exactly one .crate file, found {len(crates)}")
    with tarfile.open(crates[0]) as tar:
        tar.extractall(tmp / "unpacked", filter="data")
    dirs = [d for d in (tmp / "unpacked").iterdir() if d.is_dir()]
    if len(dirs) != 1:
        sys.exit("gate: ERROR: the package must unpack to one folder")
    # A PATH with the Rust tools and C tools only; python3, node and git answer 127.
    bin_dir = tmp / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found is None:
            sys.exit(f"gate: ERROR: tool {tool} is missing for the package test")
        os.symlink(found, bin_dir / tool)
    for tool in ("python3", "node", "git"):
        script = bin_dir / tool
        script.write_text(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bin_dir)
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_NET_OFFLINE"] = "true"
    # The unpacked files have old times and a new path: drop the old build of this crate, so no
    # test binary keeps the path of an earlier run.
    subprocess.run(
        ["cargo", "clean", "-p", "ricemath-diamond", "--offline"], cwd=dirs[0], env=env, capture_output=True, text=True
    )
    run = subprocess.run(
        ["cargo", "test", "--offline"], cwd=dirs[0], env=env, capture_output=True, text=True
    )
    if run.returncode != 0:
        print(run.stdout)
        print(run.stderr, file=sys.stderr)
        sys.exit(f"gate: ERROR: cargo test of the unpacked package failed (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("gate: ERROR: the unpacked package ran 0 tests")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "bibliography register: every public function has its sources and its method (standard-library check)"
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
# File guard, not a tool skip: the tree may have no C sources.
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
# File guard, not a tool skip: the tree may have no JavaScript sources.
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "Java: javac -Xlint:all -Werror, javadoc -Xdoclint:all, tests over the C library"
nice -n 10 cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
JAVA_OUT=target/java
rm -rf "$JAVA_OUT"
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test-classes" "$JAVA_OUT/doc"
python3 -I java/gen_methods.py >/dev/null
git diff --quiet -- java/src/main/java/com/ricemath/diamond/Diamond.java \
  || fail "java/src/main/java/com/ricemath/diamond/Diamond.java differs from java/gen_methods.py output"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" java/src/main/java/com/ricemath/diamond/*.java
javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$JAVA_OUT/doc" java/src/main/java/com/ricemath/diamond/*.java
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test-classes" java/src/test/java/*.java
for t in CoverageTest ErrorTest ReplayTest ThreadTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib="$PWD/target/release/libricemath_diamond_capi.so" \
    -cp "$JAVA_OUT/classes:$JAVA_OUT/test-classes" "$t"
done
mkdir -p "$JAVA_OUT/platform-classes"
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/platform-classes" \
  java/src/test/java/com/ricemath/diamond/PlatformTest.java
java --enable-native-access=ALL-UNNAMED -cp "$JAVA_OUT/classes:$JAVA_OUT/platform-classes" \
  com.ricemath.diamond.PlatformTest

step "C#: dotnet build (no package source), dotnet format, tests over the C library"
nice -n 10 cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I csharp/gen_methods.py >/dev/null
git diff --quiet -- csharp/src/Diamond.g.cs csharp/src/Native.g.cs \
  || fail "csharp/src differs from csharp/gen_methods.py output"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
CS_NOSRC="$PWD/target/csharp/empty-nuget.config"
mkdir -p target/csharp
printf '<configuration><packageSources><clear /></packageSources></configuration>\n' > "$CS_NOSRC"
dotnet restore csharp/tests/RiceMath.Diamond.Tests.csproj --configfile "$CS_NOSRC"
dotnet build csharp/tests/RiceMath.Diamond.Tests.csproj --no-restore -c Release
dotnet format csharp/tests/RiceMath.Diamond.Tests.csproj --verify-no-changes --no-restore
RICEMATH_DIAMOND_LIB="$PWD/target/release/libricemath_diamond_capi.so" \
  dotnet target/csharp/bin/RiceMath.Diamond.Tests/Release/net10.0/RiceMath.Diamond.Tests.dll

step "C#: dotnet pack for this platform, replay from the local package, no library variable"
case "$(uname -s)" in Darwin) CS_OS=osx; CS_EXT=dylib ;; *) CS_OS=linux; CS_EXT=so ;; esac
case "$(uname -m)" in arm64 | aarch64) CS_ARCH=arm64 ;; *) CS_ARCH=x64 ;; esac
CS_RID="$CS_OS-$CS_ARCH"
CS_PKG="$PWD/target/csharp/pkg"
CS_RT="$PWD/target/csharp/runtimes"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf "$CS_PKG" "$CS_RT" target/csharp/pkgcache target/csharp/bin/RiceMath.Diamond.PackageTests target/csharp/obj/RiceMath.Diamond.PackageTests
mkdir -p "$CS_PKG" "$CS_RT/$CS_RID/native"
cp "target/release/libricemath_diamond_capi.$CS_EXT" "$CS_RT/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.Diamond.csproj -c Release -o "$CS_PKG" -p:NativeDir="$CS_RT"
python3 -I csharp/check_package.py "$CS_PKG/RiceMath.Diamond.$CS_VERSION.nupkg" Cargo.toml "$CS_RID"
printf '<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$CS_PKG" > target/csharp/package-nuget.config
dotnet restore csharp/tests/package/RiceMath.Diamond.PackageTests.csproj --configfile target/csharp/package-nuget.config \
  --packages "$PWD/target/csharp/pkgcache" -p:DiamondPackageVersion="$CS_VERSION"
dotnet build csharp/tests/package/RiceMath.Diamond.PackageTests.csproj --no-restore -c Release -p:DiamondPackageVersion="$CS_VERSION"
env -u RICEMATH_DIAMOND_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  dotnet target/csharp/bin/RiceMath.Diamond.PackageTests/Release/net10.0/RiceMath.Diamond.PackageTests.dll

step "C#: bash csharp/pack.sh (pack, check, replay from the local package)"
bash csharp/pack.sh || fail "csharp/pack.sh failed"
python3 -I - .github/workflows/nuget.yml <<'PY' || fail "nuget.yml check failed"
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
assert "name: nuget-package" in text, "nuget.yml uploads no nuget-package"
assert "environment:" not in text and "NUGET_API_KEY" not in text, "nuget.yml publishes"
for line in text.splitlines():
    m = re.match(r"\s*(?:-\s+)?uses:\s+(\S+)", line)
    if m:
        assert re.fullmatch(r"[\w.-]+/[\w.-]+(/[\w./-]+)?@[0-9a-f]{40}", m.group(1)), f"action not pinned: {line}"
PY

step "Java jar: library packed under native/, replay from the jar, pom.xml and maven.yml checks"
JAR_DIR="$JAVA_OUT/jar"
rm -rf "$JAR_DIR"
case "$(uname -s)" in Darwin) JAR_OS=macos ;; *) JAR_OS=linux ;; esac
case "$(uname -m)" in arm64 | aarch64) JAR_ARCH=aarch64 ;; *) JAR_ARCH=x86_64 ;; esac
mkdir -p "$JAR_DIR/stage/native/$JAR_OS-$JAR_ARCH"
cp target/release/libricemath_diamond_capi.so "$JAR_DIR/stage/native/$JAR_OS-$JAR_ARCH/"
jar --create --file "$JAR_DIR/ricemath-diamond.jar" -C "$JAVA_OUT/classes" . -C "$JAR_DIR/stage" native
for t in CoverageTest ErrorTest ReplayTest ThreadTest; do
  env -u RICEMATH_DIAMOND_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED \
    -cp "$JAR_DIR/ricemath-diamond.jar:$JAVA_OUT/test-classes" "$t"
done
python3 -I - java/pom.xml Cargo.toml .github/workflows/maven.yml <<'PY' || fail "pom.xml or maven.yml check failed"
import re
import sys
import xml.etree.ElementTree as ET

pom_path, cargo_path, workflow_path = sys.argv[1:4]
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse(pom_path).getroot()
cargo = re.search(r'^version = "([^"]*)"', open(cargo_path, encoding="utf-8").read(), re.M).group(1)
fields = {
    "groupId": "com.ricemath",
    "artifactId": "ricemath-diamond",
    "version": cargo,
    "name": None,
    "description": None,
    "url": "https://ricemath.com",
}
for key, want in fields.items():
    node = root.find("m:" + key, ns)
    assert node is not None and node.text, "pom.xml has no " + key
    assert want is None or node.text == want, "pom.xml " + key + " is " + node.text
licenses = [n.text for n in root.findall("m:licenses/m:license/m:name", ns)]
assert len(licenses) == 2, "pom.xml needs the two licences"
assert root.find("m:developers/m:developer", ns) is not None, "pom.xml has no developer"
assert root.find("m:scm/m:url", ns) is not None, "pom.xml has no scm"
assert root.find("m:dependencies", ns) is None, "pom.xml must have no dependency"
text = open(workflow_path, encoding="utf-8").read()
assert "environment: maven-central" in text, "maven.yml has no environment maven-central"
assert "refs/tags/v" in text, "maven.yml publishes on no v tag"
assert text.count("if: github.event_name == 'push'") == 1, "maven.yml must have one publish condition"
for line in text.splitlines():
    stripped = line.strip().removeprefix("- ")
    if stripped.startswith("uses:"):
        assert re.match(r"uses: [\w.-]+/[\w./-]+@[0-9a-f]{40} # \S+$", stripped), "bad uses line: " + line
        assert "ricemath/" not in stripped, "uses names another repository workflow: " + line
PY

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo clippy and test with --features simd (AVX2 kernels, scalar kernel forced)"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd

step "SIMD benchmark document and README checks"
cargo test --offline --locked $J --features simd --bench batch

step "ARM64 SIMD gate regression tests"
node --test tests/simd_gate.mjs

# ARM64 SIMD checks begin.
step "ARM64 NEON clippy and emulated batch tests"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L ${QEMU_LD_PREFIX:-/usr/aarch64-linux-gnu}" \
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch --test batch_simd
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L ${QEMU_LD_PREFIX:-/usr/aarch64-linux-gnu}" \
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch --test batch_simd
# ARM64 SIMD checks end.

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-diamond-capi
mkdir -p target/capi

step "Python bindings: lint and format"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python bindings: pytest"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-diamond-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_DIAMOND_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q python/tests

step "Python pyo3 package: clippy"
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings

step "Python: wheel build (maturin, pyo3), install and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing; the wheel step builds with it"
rm -rf target/wheels target/wheel-venv
bash tools/python/stage_licences.sh
(cd python && CARGO_BUILD_JOBS=2 maturin build --release --offline --locked -o ../target/wheels)
wheels=(target/wheels/pyrmathdiamond-0.2.0-cp311-abi3-*.whl)
[ "${#wheels[@]}" -eq 1 ] && [ -f "${wheels[0]}" ] || fail "expected exactly one pyrmathdiamond-0.2.0-cp311-abi3-*.whl in target/wheels"
[ "$(find target/wheels -name '*.whl' | wc -l)" -eq 1 ] || fail "target/wheels holds more than one wheel"
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "the wheel licence files differ from the repository root"
python3 -I -c 'import sys, zipfile; names = set(zipfile.ZipFile(sys.argv[1]).namelist()); need = {"pyrmathdiamond/_native_pyo3.abi3.so", "pyrmathdiamond/_functions.py", "pyrmathdiamond/_native.py"}; sys.exit(0 if need <= names else 1)' "${wheels[0]}" \
  || fail "the wheel does not hold the pyo3 module pyrmathdiamond/_native_pyo3.abi3.so and the ctypes layer"
python3 -I - "${wheels[0]}" <<'PY' || fail "the wheel licence files differ from the repository root"
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [name for name in names if name.rsplit("/", 1)[-1] == filename]
        assert len(matches) == 1, (filename, matches)
        assert wheel.read(matches[0]) == Path(filename).read_bytes(), filename
PY
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${wheels[0]}"
(
  cd target/wheel-venv
  unset RICEMATH_DIAMOND_LIB PYTHONPATH
  found="$(bin/python -I -c 'import pyrmathdiamond, pyrmathdiamond._native_pyo3 as m; assert pyrmathdiamond._impl is m; print(m.__file__)')" \
    || fail "the installed wheel does not use pyrmathdiamond._native_pyo3"
  case "$found" in "$PWD"/*) ;; *) fail "pyrmathdiamond._native_pyo3 is not imported from the wheel venv: $found" ;; esac
  # The ctypes layer of the parity test loads the C library of the release build.
  PYRMATHDIAMOND_WHEEL="$OLDPWD/${wheels[0]}" RICEMATH_DIAMOND_LIB="$OLDPWD/target/release/libricemath_diamond_capi.so" \
    RICEMATH_DIAMOND_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    bin/python -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_bdd_pyo3_wheel.py"
)

step "Python: keep.rs matches the C header"
python3 -I tools/gen_keep.py --check

step "Python: free-threaded feature checks with the normal Python"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

step "Python: source package holds the sources, no built library, and installs without _lib/"
rm -rf target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PY' || fail "the source package has wrong contents"
import sys, tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
assert len(archives) == 1, archives
names = [n.split("/", 1)[1] for n in tarfile.open(archives[0]).getnames() if "/" in n]
for need in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    assert need in names, f"missing {need}"
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, bad
PY
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_diamond.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_diamond.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-diamond-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_diamond_capi.a

step "C library: header names equal the exported symbols"
sed -nE 's/^(int32_t |size_t |const char \*)(rm_diamond_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_diamond.h | LC_ALL=C sort > target/capi/header-names.txt
test "$(wc -l < target/capi/header-names.txt)" -eq 77
nm -g --defined-only target/release/libricemath_diamond_capi.a | sed -nE 's/^[0-9a-f]+ T (rm_diamond_[a-z0-9_]+)$/\1/p' | LC_ALL=C sort > target/capi/symbols.txt
diff -u target/capi/header-names.txt target/capi/symbols.txt

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_diamond_capi -lm -o target/capi/example-shared
awk '/<!-- expected output of capi\/examples\/example.c -->/ { marked=1; next } marked && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Fortran: module matches the C header"
python3 -I fortran/tools/gen_module.py --check

step "Fortran: build and tests against the static C library, example output as in fortran/README.md"
# fpm does not relink when only the library changes; a folder named by its hash makes it do so.
fortran_lib="target/fortran/$(sha256sum target/release/libricemath_diamond_capi.a | cut -c1-16)"
mkdir -p "$fortran_lib"
cp target/release/libricemath_diamond_capi.a "$fortran_lib/"
fortran_args=(--flag "-std=f2018 -fcheck=all" --c-flag "-I$PWD/capi/include -Wall -Wextra -Werror" --link-flag "-L$PWD/$fortran_lib")
(cd fortran && fpm test "${fortran_args[@]}")
(cd fortran && fpm run --example demo "${fortran_args[@]}") | grep -E '^(distance|kind|argument|reason):' > target/fortran/demo.actual
awk '/<!-- program of fortran\/example\/demo.f90 -->/ { marked=1; next } marked && /^```fortran$/ { block=1; next } block && /^```$/ { exit } block { print }' fortran/README.md > target/fortran/readme-program
awk '/<!-- expected output of fortran\/example\/demo.f90 -->/ { marked=1; next } marked && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' fortran/README.md > target/fortran/readme-expected
diff -u target/fortran/readme-program fortran/example/demo.f90
diff -u target/fortran/readme-expected target/fortran/demo.actual

step "COBOL: build and run every test of cobol/ against the static C library"
bash cobol/run_tests.sh
cobc -x -free -I cobol/copy -fstatic-call -o target/cobol/demo cobol/example/demo.cob \
  target/release/libricemath_diamond_capi.a -lm -ldl -lpthread
target/cobol/demo > target/cobol/demo.actual
awk '/<!-- expected output of cobol\/example\/demo.cob -->/ { marked=1; next } marked && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' cobol/README.md > target/cobol/readme-expected
diff -u target/cobol/readme-expected target/cobol/demo.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  orig="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$orig" || fail "$copy differs from $orig"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
(cd "$tmp/go" && env -u RICEMATH_REPO_TESTS CGO_ENABLED=0 bash -c 'test "$(go list -m)" = ricemath.com/diamond && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff')
rm -rf "$tmp"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
mkdir -p target/wasm
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-diamond-wasm
cp target/wasm32-unknown-unknown/release/ricemath_diamond_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_diamond_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-diamond-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_diamond_wasm.wasm target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs

step "npm package licence files match the repository root"
cp target/wasm/ricemath_diamond_wasm.wasm wasm/js/
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp "$file" "wasm/js/$file"
done
python3 -I - <<'PY' || fail "the npm package file list omits a licence file"
import json
from pathlib import Path

files = json.loads(Path("wasm/js/package.json").read_text(encoding="utf-8"))["files"]
assert all(name in files for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")), files
PY

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '/<!-- expected output of wasm\/js\/example.mjs -->/ { marked=1; next } marked && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
node wasm/js/example.mjs target/wasm/ricemath_diamond_wasm.wasm > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual

step "Perl: perl -c and podchecker (perl/)"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  pod_rc=0
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || pod_rc=$?
  printf '%s\n' "$pod_out"
  test "$pod_rc" -eq 0
  if printf '%s\n' "$pod_out" | grep -E '^\*\*\* (ERROR|WARNING)' >/dev/null; then
    echo "podchecker reported an error or warning in $f"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
if grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include=Makefile.PL | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "a no critic line needs a named policy and ' -- ' reason"
  exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-diamond-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-diamond-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_DIAMOND_LIB="$PWD/target/release/libricemath_diamond_capi.so" RICEMATH_DIAMOND_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: build and install the package into a temporary library, run testthat (r/)"
require_tool Rscript
require_tool R
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-diamond-capi
r_lib=$(mktemp -d)
R_LIBDIR="$PWD/target/release"
RICEMATH_DIAMOND_LIBDIR="$R_LIBDIR" R CMD INSTALL --no-docs --library="$r_lib" r >/dev/null
(cd r/tests && LD_LIBRARY_PATH="$R_LIBDIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" R_LIBS="$r_lib" Rscript -e 'library(testthat); library(ricemathdiamond); res <- as.data.frame(test_dir("testthat", reporter = "summary", stop_on_failure = TRUE)); cat("R tests:", nrow(res), "files-blocks\n")')
rm -rf "$r_lib"

step "Perl: standalone tarball test outside the repository"
perl_lib="$PWD/target/release/libricemath_diamond_capi.so"
test -f "$perl_lib" || perl_lib="$PWD/target/release/libricemath_diamond_capi.dylib"
perl_src=$(mktemp -d)
perl_out=$(mktemp -d)
cp -R perl/. "$perl_src/"
(cd "$perl_src" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_src/Math-RiceMath-Diamond-v0.2.0.tar.gz" -C "$perl_out"
(cd "$perl_out/Math-RiceMath-Diamond-v0.2.0" && perl Makefile.PL && RICEMATH_DIAMOND_LIB="$perl_lib" make test)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true)
bad="$bad$(grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\([^,]+,[^,]+,[^,)]*[A-Za-z]' || true)"
if [ -n "$bad" ]; then printf 'lint exception without a reason:\n%s\n' "$bad"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if command -v "$t" >/dev/null 2>&1; then
    if "$t" --help | grep -q -- '--ci'; then "$t" --ci matlab
    else "$t" matlab; fi
  fi
done

step "MATLAB: MEX gateway C lint"
if command -v mkoctfile >/dev/null 2>&1; then
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"; fi
  if command -v cppcheck >/dev/null 2>&1; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INC" matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if command -v octave >/dev/null 2>&1 && command -v mkoctfile >/dev/null 2>&1; then
  cargo build --offline --locked $J --release -p ricemath-diamond-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_diamond_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_diamond_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-diamond-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_DIAMOND_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if command -v node >/dev/null 2>&1; then node excel/tools/addin.mjs functions-json --check
  else echo "SKIPPED: node"; fi
else echo "SKIPPED: excel/tools/addin.mjs"; fi

step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node"; fi
else echo "SKIPPED: tsc"; fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad=$(grep -rnE '(^|[[:space:]])(//|/\*)[[:space:]]*eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line [@A-Za-z0-9_/-]+(, *[@A-Za-z0-9_/-]+)* -- [^[:space:]]' || true)
if [ -n "$bad" ]; then printf 'lint exception needs a rule and reason:\n%s\n' "$bad"; exit 1; fi
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else echo "SKIPPED: eslint/typescript-eslint"; fi
if command -v prettier >/dev/null 2>&1; then prettier --config excel/package.json --check excel
else echo "SKIPPED: prettier"; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if command -v node >/dev/null 2>&1; then node excel/tools/addin.mjs check-manifest
  else echo "SKIPPED: node"; fi
else echo "SKIPPED: excel/manifest.xml"; fi

step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f target/wasm/ricemath_diamond_wasm.wasm ]; then
  RICEMATH_DIAMOND_WASM="$PWD/target/wasm/ricemath_diamond_wasm.wasm" RICEMATH_DIAMOND_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else echo "SKIPPED: node or wasm target"; fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then node excel/tools/addin.mjs build target/excel/dist
  else echo "SKIPPED: node or tsc"; fi
else echo "SKIPPED: excel/tools/addin.mjs"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: $XLL_CC"; return 1; fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then echo "SKIPPED: Rust target $XLL_TARGET"; return 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  xll_start=$SECONDS
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-diamond-capi
  echo "XLL static library: $((SECONDS-xll_start)) s"
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  xll_start=$SECONDS
  mkdir -p target/xll
  XLL_LIB="target/$XLL_TARGET/release/libricemath_diamond_capi.a"
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-diamond-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_diamond.xll
  "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
  echo "XLL cross build: $((SECONDS-xll_start)) s"
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  xll_start=$SECONDS
  XLL_SYS=$("$XLL_CC" -print-sysroot)
  if [ -z "$XLL_SYS" ]; then XLL_SYS=/usr/x86_64-w64-mingw32; fi
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include"
  else echo "SKIPPED: clang-tidy"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c
  else echo "SKIPPED: cppcheck"; fi
  echo "XLL lint: $((SECONDS-xll_start)) s"
fi
step "XLL: UDF harness under wine"
if xll_ready; then
  if command -v wine >/dev/null 2>&1; then
    xll_start=$SECONDS
    cargo run --offline --locked $J --quiet -p ricemath-diamond-wasm --example fixture_results > target/xll/fixture_results.tsv
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_diamond.xll target/xll/fixture_results.tsv tests/fixtures
    echo "XLL wine harness: $((SECONDS-xll_start)) s"
  else echo "SKIPPED: wine"; fi
fi

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then "$BASH" kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then "$BASH" php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then "$BASH" swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then "$BASH" vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
