Task: repair reported independent-verification lint findings.
Read repository rules and verification followups; keep scope fixed.
Apply formatting repairs, then run focused checks through mw-test.
Confirmed existing repair ledger and regressions; applied rustfmt to tests/sverif.rs. Running focused verification next.
Focused five-file mw-test passed; sverif 103 passed, zero ignored. Formatting, workspace Clippy, Ruff, lint baseline and fixture integrity passed; checking SIMD and pyo3 next.
SIMD Clippy passed. Final verification and status review complete; full gate remains reserved for merge tests, with no gate pass claimed.
Python-extension Clippy passed too. Finished: formatting fixes and changelog written; all requested lint commands and focused tests pass. No git write or whole-gate command run.
