Review the independent-check findings and preserve the existing task scope.
Repair gaps with focused regression evidence and document repository limits.
Run focused tests through mw-test; the full gate belongs to merge tests.
Base already includes core documentation, O/X, edge/property and comparator repairs; report recheck text is stale. Next: add explicit upstream skip reasons and regression coverage.
mw-test selected zero files and added an unsupported Cargo flag; use --full with explicitly named integration tests. No tests passed in that attempt.
New upstream-metadata regression failed on missing upstream_reason; generator now annotates all retained rows without changing numerical columns. Next: reconcile current findings and rerun focused suites.
Both new regressions demonstrated red before repair. Follow-up ledger now accounts for all finding subsets and tool limits; batch example status and binding-test references corrected. Focused suites running.
Focused sverif suite passes 103 tests. Lint checker caught three new Python lint violations; fix them before final validation. Fixture manifest still matches all five files.
Lint standard passes after fixing Python line length and exception wording; all five original fixture hashes match. Supplemental inventory/docs/replay/batch tests pass. Checking focused Clippy and metadata preservation.
Focused Clippy passes with warnings denied; metadata comparison proves all original columns unchanged on 131 rows. Annotation idempotence and refusal of unchecked upstream values pass. Final focused suite and documentation evidence complete; gate reserved for merge tests.
