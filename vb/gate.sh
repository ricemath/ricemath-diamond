#!/usr/bin/env bash
# Visual Basic gate: builds the C library, the C# assembly and the Visual Basic projects with no
# package source, runs the tests, and runs the example of vb/README.md against its stated output.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "Visual Basic gate: $*" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc" "$OUT/example"
cargo build --release --offline --locked -p ricemath-diamond-capi
LIB="$PWD/target/release/libricemath_diamond_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"
# The replay data is the committed data of tests/fixtures; the C# step of tools/gate.sh reads the same files.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] || fail "tests/fixtures has no replay data"
NOSRC="$PWD/$OUT/nosrc"
for p in vb/tests/RiceMath.Diamond.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$p" -p:RestoreSources="$NOSRC"
  dotnet build "$p" --no-restore -c Release -warnaserror
done
RICEMATH_DIAMOND_LIB="$LIB" \
  dotnet "$OUT/bin/RiceMath.Diamond.Vb.Tests/Release/net10.0/RiceMath.Diamond.Vb.Tests.dll" "$PWD"
# The example and its output come from the page; the page and vb/example/Program.vb must agree.
python3 -I - vb/README.md "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
m = re.search(r"```vb\n(.*?)```\n\n```text\n(.*?)```", text, re.S)
if not m:
    sys.exit("vb/README.md: no example with an output block")
out = Path(sys.argv[2])
(out / "Program.vb").write_text(m.group(1))
(out / "expected.txt").write_text(m.group(2))
PY
diff "$OUT/example/Program.vb" vb/example/Program.vb || fail "the example of the page differs from vb/example/Program.vb"
RICEMATH_DIAMOND_LIB="$LIB" dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
echo "Visual Basic gate: all tests and the example of the page passed"
