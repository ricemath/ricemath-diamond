#!/usr/bin/env bash
# Swift package gate: builds the C library, builds the package with warnings as errors, runs the XCTest
# tests, and runs the example of swift/README.md against its stated output.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "Swift gate: $*" >&2; exit 1; }
OUT="$PWD/target/swift"
mkdir -p "$OUT/example"
cargo build --release --offline --locked -p ricemath-diamond-capi
LIB="$PWD/target/release/libricemath_diamond_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"
# The replay data is in tests/fixtures; no earlier step writes it.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] || fail "tests/fixtures has no replay data"
python3 -I swift/gen_swift.py
git diff --quiet -- swift/Sources/RiceMathDiamond/Diamond.swift \
  || fail "swift/Sources/RiceMathDiamond/Diamond.swift differs from swift/gen_swift.py output"
LINK=(-Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
EXEC=$(grep -Eo 'Executed [0-9]+ tests?' "$OUT/test.log" | tail -n 1 | grep -Eo '[0-9]+' || true)
[ -n "$EXEC" ] && [ "$EXEC" -gt 0 ] || fail "no XCTest test was executed"
grep -q ' skipped' "$OUT/test.log" && fail "a test was skipped"
grep -Eq 'Executed [0-9]+ tests?, with 0 failures' "$OUT/test.log" || fail "a test failed"
# The example and its output come from the page.
python3 -I - swift/README.md "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
m = re.search(r"```swift\n(.*?)```\n\n```text\n(.*?)```", text, re.S)
if not m:
    sys.exit("swift/README.md: no example with an output block")
out = Path(sys.argv[2])
(out / "main.swift").write_text(m.group(1))
(out / "expected.txt").write_text(m.group(2))
PY
cmp -s "$OUT/example/main.swift" swift/Sources/RiceMathDiamondExample/main.swift \
  || fail "swift/Sources/RiceMathDiamondExample/main.swift differs from the example of the page"
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathDiamondExample
"$OUT/debug/RiceMathDiamondExample" > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
echo "Swift gate: all tests and the example of the page passed"
