#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library,
# then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
unset RICEMATH_DIAMOND_LIB PYTHONPATH
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: expected one .tar.gz in $sdist_dir" >&2; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: unpack, build the wheel offline, install it.
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work/src"/*/ && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
fi
cd "$work"
site="$("$py" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
[ ! -e "$site/pyrmathdiamond/_lib" ] || { echo "sdist check: _lib/ exists in the install" >&2; exit 1; }
# The ctypes layer must load the module file, with no separate C library.
"$py" -I - <<'PY'
import importlib.util
import pyrmathdiamond
from pyrmathdiamond import _native

origin = importlib.util.find_spec("pyrmathdiamond._native_pyo3").origin
assert _native.load()._name == origin, (_native.load()._name, origin)
PY
RICEMATH_DIAMOND_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
