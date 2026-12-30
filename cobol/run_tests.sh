#!/usr/bin/env bash
# Build and run the COBOL tests against the static C library (cargo build -p ricemath-diamond-capi --release).
# Needs cobc (GnuCOBOL 3 or later); a missing cobc or library is an error. Run from anywhere.
# Last line of a good run: COBOL TESTS OK.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "cobol: cobc is not installed" >&2; exit 1; }
lib=target/release/libricemath_diamond_capi.a
[ -f "$lib" ] || { echo "cobol: $lib is missing; run cargo build --release -p ricemath-diamond-capi" >&2; exit 1; }
out=target/cobol
mkdir -p "$out"
for t in replay functions; do
  cobc -x -free -Wall -I cobol/copy -fstatic-call -o "$out/$t" "cobol/test/$t.cob" "$lib" -lm -ldl -lpthread
done
"$out/replay" tests/fixtures/values.tsv
for f in copies weyl ptm fidelity pdiscrim; do
  "$out/functions" "tests/data/$f.tsv"
done
echo "COBOL TESTS OK"
