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
