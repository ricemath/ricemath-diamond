#!/usr/bin/env bash
# PHP package gate: builds the C library, checks the generated declarations, lints each file,
# runs the tests, and runs the example of php/README.md against its stated output.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
fail() { echo "PHP gate: $*" >&2; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
OUT=target/php
rm -rf "$OUT"
mkdir -p "$OUT"
python3 -I tools/gen_php.py --check || fail "php/src/declarations.h differs from tools/gen_php.py output"
cargo build --release --offline --locked -p ricemath-diamond-capi
LIB="$PWD/target/release/libricemath_diamond_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"
# The replay data is in tests/fixtures; the Java step of tools/gate.sh writes none, so no command is needed.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] || fail "tests/fixtures has no replay data"
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done
run() {
  RICEMATH_DIAMOND_LIB="$LIB" RICEMATH_FIXTURES="$PWD/tests/fixtures" php -d ffi.enable=1 -d error_reporting=-1 "$@"
}
for t in coverage replay errors loader page; do
  run "php/tests/$t.php"
done
# The example and its output come from the page.
python3 -I - php/README.md "$OUT" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
m = re.search(r"```php\n(.*?)```\n\n```text\n(.*?)```", text, re.S)
if not m:
    sys.exit("php/README.md: no example with an output block")
out = Path(sys.argv[2])
(out / "example.php").write_text(m.group(1))
(out / "expected.txt").write_text(m.group(2))
PY
run -d auto_prepend_file=php/src/autoload.php "$OUT/example.php" > "$OUT/actual.txt"
diff "$OUT/expected.txt" "$OUT/actual.txt" || fail "the example output differs from the page"
echo "PHP gate: all tests and the example of the page passed"
