#!/usr/bin/env bash
# Install the R package into a temporary library and run its testthat tests.
# Use: tools/r/run_tests.sh (after cargo build --release -p ricemath-diamond-capi). Offline.
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
cd "$(dirname "$0")/../.."
lib=$(mktemp -d)
trap 'rm -rf "$lib" r/src/*.o r/src/*.so' EXIT
cmp capi/include/ricemath_diamond.h r/src/ricemath_diamond.h
RICEMATH_DIAMOND_LIBDIR="$PWD/target/release" R CMD INSTALL --no-docs --library="$lib" r
R_LIBS="$lib" Rscript -e 'library(testthat); library(ricemathdiamond); test_dir("r/tests/testthat", stop_on_failure = TRUE)'
