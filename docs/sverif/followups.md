KEY_TAIL: SVERIF-FIX-R3-1-EXTRA-FN-ORACLE-ROUTES
TITLE: Add fresh oracle routes for the 14 B37 extra functions
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (core), statements D2.3, D2.6, D2.9, D2.10, D2.13, D7.3. No ignored tests to turn on. Add fresh O and X routes from tools/oracle/ formulas for schatten_norm, state_fidelity, the copy functions, the Pauli/depolarizing/PTM discrimination functions, pauli_transfer_matrix, process_fidelity, unitarity, weyl_channel_diamond, dephasing_diamond and weyl_channel_choi, with per-case k, and replay them in both precisions. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py run with mpmath 1.4.1, When it writes tests/sverif/generated/fresh_points.tsv, Then each of the 37 functions has fresh rows with O, X and a generator-derived k.
2. Given each fresh row of an extra function, When `cargo test --offline --test sverif` replays it, Then the f32 and f64 results pass within their k.
3. Given docs/sverif/report.md, When D2.3, D2.6, D2.9, D2.10, D2.13 and D7.3 are read, Then each is yes with the test name, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-EDGE-ERROR-PROBES
TITLE: Prove the D3 edge, range and error statements one by one
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (core), statements D3.1 to D3.18. No ignored tests to turn on. Add one focused probe per D3 statement: finite boundaries (zero, negative, subnormal, large), dimension endpoints, slice lengths and output tails, Hermitian/unitary/PSD tolerances, prior endpoints, Schatten p, copy count limits including f32 counts beyond exact integers, and f32 versus f64 overflow. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D3 statement, When `cargo test --offline --test sverif` runs, Then a named test checks that statement in f32 and f64 and passes in under 5 seconds.
2. Given a probe that shows wrong code, When the test is written, Then it is `#[ignore]` with the finding id and the report grades that finding.
3. Given docs/sverif/report.md, When D3.1 to D3.18 are read, Then each is yes with its test name, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-3-PROPERTY-SWEEP
TITLE: Add a fresh property sweep for the D4 statements
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (core), statements D4.1 to D4.21. No ignored tests to turn on. Check each D4 property on fresh seeded inputs that are not fixture inputs, in both precisions, with tolerances from the spec. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D4 statement, When `cargo test --offline --test sverif` runs, Then a named property test checks it on fresh seeded inputs in f32 and f64 and passes in under 5 seconds.
2. Given the property tests, When their inputs are compared with tests/fixtures/ and tests/data/, Then no input is a fixture input.
3. Given docs/sverif/report.md, When D4.1 to D4.21 are read, Then each is yes with its test name, or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-4-C-WASM-INVENTORY
TITLE: Finish C and wasm B37 replay and entry inventories
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (C and wasm bindings), statements D5.1 to D5.4. No ignored tests to turn on. Replay every B37 C function in double and _f32 form against native core bits, check the infallible C helpers and the null-check order, and map every wasm entry point and lowerCamelCase function. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, wasm/tests/replay.mjs, wasm/tests/check-types.mjs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each B37 C function, When the C replay runs, Then the double and _f32 forms match core bits.
2. Given each C entry with pointer arguments, When a null is passed, Then the first null is reported, outputs stay untouched and detail is written once.
3. Given each wasm export named in D5.4, When the wasm tests run, Then each is called and checked.

KEY_TAIL: SVERIF-FIX-R3-5-DOC-UNITS-BINDING-EXAMPLES
TITLE: State units and ranges per item and inventory binding examples
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (docs), statements D6.1 and D6.4. No ignored tests to turn on. Add explicit units, valid range and layout wording to each core item that the R2-2 inventory marks SKIPPED, and add a per-function example inventory for each present binding. Files it may change: src/eigen.rs, src/norms.rs, src/pauli.rs, src/complex.rs, src/float.rs, src/error.rs, src/types.rs, src/lib.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each core public item, When `public_inventory_has_checked_example_or_skipped_reason` runs, Then its units/range/layout cell is CHECKED.
2. Given each present binding function, When the inventory is read, Then it names a compiling or executed usage example.
3. Given docs/sverif/report.md, When D6.1 and D6.4 are read, Then both are yes with evidence.
