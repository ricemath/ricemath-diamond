# DIAMOND-SVERIF-4-RECHECK-3 worker notes

Plan: list the open findings in docs/sverif/report.md and the ignored tests in tests/sverif.rs,
remove each `#[ignore]` and run `cargo test --offline --test sverif`, close findings whose test passes,
keep failing ones ignored. Retry SKIPPED statements with mpmath. Write the new grade line and rewrite
docs/sverif/followups.md (R4 rows or the grade-A line). Run tools/gate.sh last.
Why: plan 43 section 5, recheck after the R3 fix rows merged.
- tests/sverif.rs has no #[ignore]; open statements are D6.1, D6.4 (R3-5 not merged) and D7.3 (no route P).
- cargo, tools/gate.sh and the pinned venv interpreter were refused by the command runner; not retried.
- Wrote Recheck 3 in docs/sverif/report.md (grade B, base 5fe6212) and three R4 rows in followups.md.
- Last: committed docs only; the gate and the sverif tests must run in the factory.
