#!/usr/bin/env bash
# Kotlin package gate: builds the C library and the Java classes, compiles the Kotlin layer and
# its tests, runs the tests, and runs the example of kotlin/README.md against its stated output.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "Kotlin gate: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib"
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
cargo build --release --offline --locked -p ricemath-diamond-capi
LIB="$PWD/target/release/libricemath_diamond_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"
# The replay data is in tests/fixtures; no earlier step writes it, so no command is needed here.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] || fail "tests/fixtures has no replay data"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/diamond/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin/com/ricemath/diamond/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt
CP="$OUT/classes:$OUT/java:$STDLIB"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib="$LIB" -cp "$CP" "$@"
}
for t in coverage errors replay page; do
  run TestMainKt "$t"
done
# The example and its output come from the page.
python3 -I - kotlin/README.md "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
code = re.search(r"```kotlin\n(.*?)```\n\n```text\n(.*?)```", text, re.S)
if not code:
    sys.exit("kotlin/README.md: no example with an output block")
out = Path(sys.argv[2])
(out / "Example.kt").write_text(code.group(1))
(out / "expected.txt").write_text(code.group(2))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example/classes" "$OUT/example/Example.kt"
run_example() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.diamond.lib="$LIB" -cp "$OUT/example/classes:$CP" ExampleKt
}
run_example > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
echo "Kotlin gate: all tests and the example of the page passed"
