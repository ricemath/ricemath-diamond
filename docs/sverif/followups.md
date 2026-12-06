KEY_TAIL: SVERIF-FIX-1-ORACLE-COVERAGE
TITLE: Complete fresh oracle and edge coverage
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F1 and F3. No ignored tests to turn on. Allowed files: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tests/common/mod.rs and tests/replay_guard.rs; generated values must come only from the generator. Complete the B37 route inventory, justify tolerances from the oracle mirror without tuning to Rust, reject NaN residuals, check eigenvectors through independent reconstruction, and record tool/version limitations honestly. Reuse existing tests; retain every passing check. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every B37 public function and each float type, When tests/sverif.rs::fresh_points_f32 and fresh_points_f64 replay generated main/range/regime cases, Then independent O/X values pass applicable documented bounds and no input duplicates fixtures or tests/data after either rounding.
2. Given NaN output and deliberately wrong eigenvectors, When tests/replay_guard.rs exercises the comparison and tests/sverif.rs exercises reconstruction, Then both mutations are rejected without increasing bounds.
3. Given all D3 and D4 statements, When the tests/sverif.rs edge/property inventory runs, Then each sampled outcome has independent evidence or an explicit source/tool skip, and each new test finishes under one minute.

KEY_TAIL: SVERIF-FIX-2-DOC-CONTRACTS
TITLE: State per-function precision and citation rules
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F2. No ignored tests to turn on. Allowed files: Rust public documentation in src/, spec/ citations where needed, PLAN.md and tests/fn_docs.rs. Document the caller-type arithmetic rule for general algorithms and the f64-then-round rule only where published f64 coefficients actually apply; preserve truthful unread/missing citation metadata. Correct stale function/binding inventories without changing release scope or numerical code.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public numerical function, When tests/fn_docs.rs checks its docs, Then each names its arithmetic precision and source/locator/read status without claiming an unread source was read.
2. Given the 37-function spec inventory and present bindings, When tests/fn_docs.rs checks release wording, Then counts and current-versus-later scope agree with declarations.

KEY_TAIL: SVERIF-FIX-3-BINDING-ERRORS
TITLE: Finish existing binding replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1, binding subset. No ignored tests to turn on. Allowed files: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/diamondcgo_test.go, python/tests/ and docs/sverif/report.md. Map every existing base declaration and reachable error classification to replay/boundary evidence; do not require functions absent from the base or add an absent binding. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each existing binding declaration, When the binding replay tests run, Then every declared numerical function is exercised in its supported precisions against core bits and independent core oracle checks remain separate.
2. Given reachable boundary/core errors, When capi/tests/replay.rs, wasm/tests/replay.mjs, go/cgo/diamondcgo_test.go and python/tests/test_replay.py exercise them, Then classifications and named argument order match the base contract; unreachable cases have explicit explanations.
