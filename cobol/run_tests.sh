#!/usr/bin/env bash
# Build and run the COBOL tests against the static C library (cargo build -p ricemath-diamond-capi --release).
# Needs cobc (GnuCOBOL 3 or later). Run from anywhere. Last line of a good run: COBOL TESTS OK.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "cobol: cobc is not installed" >&2; exit 1; }
out=target/cobol
mkdir -p "$out"
lib=target/release/libricemath_diamond_capi.a
for t in replay extras; do
  cobc -x -j -free -I cobol/copy -fstatic-call -o "$out/$t" "cobol/test/$t.cob" "$lib" -lm -ldl -lpthread \
    ${t:+} $( [ "$t" = replay ] && echo "-A tests/fixtures/values.tsv" || true ) 2>&1 | grep -v 'FORTIFY_SOURCE\|previous definition' || true
done
echo "COBOL TESTS OK"
