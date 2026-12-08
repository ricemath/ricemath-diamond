# DIAMOND-SVERIF-4-RECHECK-3 worker notes

Plan: list the open findings in docs/sverif/report.md and the ignored tests in tests/sverif.rs,
remove each `#[ignore]` and run `cargo test --offline --test sverif`, close findings whose test passes,
keep failing ones ignored. Retry SKIPPED statements with mpmath. Write the new grade line and rewrite
docs/sverif/followups.md (R4 rows or the grade-A line). Run tools/gate.sh last.
Why: plan 43 section 5, recheck after the R3 fix rows merged.
