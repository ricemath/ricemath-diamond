KEY_TAIL: SVERIF-FIX-R2-1-BINDING-REPLAY-ERRORS
TITLE: Finish wasm, Go and Python replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (bindings), statements D5.5 to D5.7, D5.9, D5.11. No ignored tests to turn on. Map every declared binding function and each reachable error class (NullPointer, Panic, Unknown, InvalidInput, NoValue) to replay or boundary evidence in each binding. Files it may change: wasm/tests/replay.mjs, go/cgo/diamondcgo_test.go, python/tests/test_replay.py, python/tests/test_part2.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each declared binding function, When the wasm, Go and Python replay tests run, Then both precisions match core bits.
2. Given each reachable error class, When the binding error tests run, Then the class and argument order match the base contract, and each unreachable class has a written reason.

KEY_TAIL: SVERIF-FIX-R2-2-EDGE-DOC-INVENTORY
TITLE: Add per-case k and exhaustive edge, example and doc checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 (core), statements D2.1 to D2.11, D6.1, D6.4. No ignored tests to turn on. Give each fresh case an independently derived k and check edge cases and public examples for every item. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each fresh case, When tests/sverif.rs replays it, Then k comes from the generator and the result passes in f32 and f64.
2. Given each public constant, error and function, When the inventory test runs, Then each has a checked example or a written SKIPPED reason.
