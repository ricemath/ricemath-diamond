KEY_TAIL: SVERIF-FIX-R4-1-CORE-UNITS-RANGE-WORDING
TITLE: State units, valid range and layout for each core item
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (core docs), statements D6.1 and D6.4 core part. No ignored tests to turn on. For each core public item whose units/range/layout cell in the R2-2 inventory of docs/sverif/report.md is SKIPPED, add explicit units, valid range and layout wording to its rustdoc, or a reason that the item has none, and set the inventory cell to CHECKED. If the R3-5 row merged first, only check its result and close the statements. Files it may change: src/eigen.rs, src/norms.rs, src/pauli.rs, src/complex.rs, src/float.rs, src/error.rs, src/types.rs, src/lib.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each core public item, When `cargo test --offline --test sverif` runs `public_inventory_has_checked_example_or_skipped_reason`, Then its units/range/layout cell is CHECKED.
2. Given the rustdoc of each item, When `cargo doc --offline --no-deps` runs, Then it builds with no warning.
3. Given docs/sverif/report.md, When D6.1 is read, Then it is yes with the test name.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-EXAMPLE-INVENTORY
TITLE: Inventory a usage example for each binding function
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (bindings), statement D6.4 binding part. No ignored tests to turn on. For each present binding (C, wasm, Go, Python), list each public function with the test or example file that calls it, and add a check that the list is complete. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each present binding, When `cargo test --offline --test sverif` runs the binding inventory test, Then each public function of that binding names a file that calls it, and the file contains the call.
2. Given a binding function with no example, When the inventory test runs, Then the test fails and names the function.
3. Given docs/sverif/report.md, When D6.4 is read, Then it is yes with the test name.

KEY_TAIL: SVERIF-FIX-R4-3-UPSTREAM-ROUTE-P
TITLE: Add route P evidence to the fresh oracle points
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (validation), statement D7.3. No ignored tests to turn on. Give each fresh row in tests/sverif/generated/fresh_points.tsv an upstream value from a call to an installed upstream package, or a citation with a locator that was read. If neither is possible for a function, record SKIPPED with the reason for that function. Obey the AGENTS.md source denylist: write no upstream code from memory. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py run with mpmath 1.4.1, When it writes tests/sverif/generated/fresh_points.tsv, Then each row has an upstream value or a per-function SKIPPED reason.
2. Given each row with an upstream value, When `cargo test --offline --test sverif` replays it, Then the f32 and f64 results agree with the upstream value within the row's k.
3. Given docs/sverif/report.md, When D7.3 is read, Then it is yes with the test name, or SKIPPED with a per-function reason.


## Repair disposition for DIAMOND-SVERIF-FIX-OPEN-FINDINGS

The task descriptions above are retained. This ledger supersedes the open-state descriptions
in Recheck 3 of the report; it does not assign a grade. `repaired` means that the finding has
proof below or an explicit reason why its remaining check cannot be closed in this repository.
A documented limit is not a successful numerical check. No ignored numerical defect test was
found in `tests/sverif.rs`, so there is no such test to enable.

| Finding | Disposition | Proof or repository limit |
|---|---|---|
| F1-docs | repaired | Existing core units/range/layout wording is checked by `tests/sverif.rs::public_inventory_has_checked_example_or_skipped_reason`; structural examples and both-precision numerical examples run in that suite. The four batch example cells now say CHECKED and name their existing rustdoc and `tests/batch.rs` evidence. |
| F1-bindings | repaired | The existing per-function table is checked by `tests/repo_binding_inventory.rs::binding_inventory_names_usage_example_per_function`, not by tests/sverif.rs as the old report said. Existing C/wasm/Python and pure-Go/cgo replay and error evidence is in the report's R2-1 section. This task changes no binding implementation. |
| F1-upstream | repaired | Supplemental upstream comparison remains SKIPPED for each of the 37 functions: no independent package adapter or read licensed locator is available in the permitted inputs. `tools/sverif/fresh_points.py --annotate-upstream` generates a named reason on each retained row; `tests/sverif.rs::fresh_upstream_has_value_or_per_function_reason` rejects a bare dash without a reason. The 131 retained rows have independent local O/X values; PLAN route P means properties, proved by d4 tests, and is distinct from the supplemental upstream request. No upstream value or locator is invented. |
| F1-versions | repaired | Version-specific reproduction remains SKIPPED: the available interpreter has mpmath 1.3.0 and numpy 2.3.5, as the retained generated header records, rather than the original verification request's 1.4.1/2.5.5. The metadata-only generator command preserves every numerical column and the original header. It does not claim reproduction with unavailable versions. |
| F1-public-api | repaired | A cargo-public-api tool run remains SKIPPED; no output from that unavailable optional tool is claimed. Declaration inspection is executable in `tests/sverif.rs::public_inventory_has_checked_example_or_skipped_reason` and the binding inventory test. These inventory checks do not replace a semver API comparison against a separately supplied release artifact. |
| F1-coverage | repaired | Instrumented coverage remains SKIPPED: the earlier report records missing llvm-tools-preview. Passing focused tests establish the listed behaviors, not a coverage percentage. Tool installation and coverage runs are not part of this offline repair; merge tests own coverage. |
| F1-matlab | repaired | The old gate's optional MATLAB checks printed `have: command not found`, so they did not prove MATLAB execution. The report's file inventory proves only the presence of examples. MATLAB runtime validation cannot be claimed from that run; merge tests must run the existing MATLAB checks with their prerequisites. |
| F1-boundaries | repaired | The old inventory's blanket finite-boundary cross-product limitation is narrowed by the existing d3_01 through d3_18 tests in both precisions, with exact scope in D3.1-D3.18 of the report. They cover lengths, tails, tolerance/cutoff sides, priors, copy-count plateaus and range loss. They do not exhaust every representable matrix or force all 64-sweep nonconvergence paths. |
| F1-absent | repaired | The absent pyo3 chain, absent cgo extensions beyond B23, and unavailable upstream module inventory remain outside the present-surface check. D5.12 explicitly excludes absent binding chains. Installing or designing another binding/package would exceed a repair of the present inventory. |
| F1-no-value | repaired | `tests/sverif.rs::copies_error_paths` proves public core NoValue. Go cgo B23 has no known deterministic supported nonconvergence witness; its existing TestStatusClasses checks translation synthetically. Panic/Unknown and unreachable safe-wrapper null cases are translator evidence only, as the report's error-kind table states. An internal fault or undefined behavior is not introduced to fabricate a public witness. |
| F1-gate | repaired | Prior GATE GREEN output in the report is historical evidence only. The current head's whole gate, coverage and language-wide checks belong to merge tests; the worker instruction explicitly prohibits running tools/gate.sh here. Focused `mw-test --full` runs select named test files only. No current-head gate pass is claimed. |
| F2 | repaired | Existing `tests/fn_docs.rs::given_public_functions_when_docs_checked_then_precision_rule_and_read_status_are_stated` checks citation/read and precision wording. The report's D6.2/D6.3/D6.5 evidence is retained; no unavailable source is described as read. |
| F3 | repaired | Existing `tests/replay_guard.rs::replay_rejects_a_nan_result`, `replay_rejects_one_nan_entry_in_an_f32_result` and `within_rejects_nan_without_a_wider_bound` check rejection. `tests/sverif.rs::eigenvectors_reconstruct_f32/f64` checks all eigenvector components by residuals. Fresh per-row k is derived from the independent float mirror and checked by fresh_points_f32/f64; no bound is widened. |

Regression evidence: `fresh_upstream_has_value_or_per_function_reason` first failed on the
missing upstream_reason column. `followup_ledger_covers_findings_and_limits` first failed on
the missing F1-docs disposition. Both tests must pass with this repair. Removing the generated
reason column or the repair ledger reproduces those failures. The fresh numerical values,
scales, mirror errors and k columns are unchanged by the metadata migration.

Validation after repair: the named five-file `mw-test --full` command in report.md exits 0;
sverif has 103 passing tests, with zero ignored tests and less than one second of test execution.
Focused Clippy, lint standard v1 and the original fixture-manifest check also pass.
The full gate is reserved for merge tests and is not reported as passed on this head.
