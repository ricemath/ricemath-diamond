I will add Python fixture replay tests using the Rust-produced bit-pattern transcript.
I will preserve fixture sources and compare status, output bits, and error details.
I will expose reusable decoding and single-call helpers for the later thread tests.
I will run focused Python checks and the repository gate, recording counts and timing here.
The transcript contains 37 numbered functions, both precisions, and f64-encoded inputs/results. The gate currently expects the caller to supply the replay environment variable; I will generate the native transcript before invoking it.
Added reusable row decoding, argument translation, output flattening, and per-call comparison helpers. Ruff passes; the first focused replay run exposed a mismatch that I am checking before the gate.
Focused replay checks 1,092 rows in 0.51 seconds: coverage passes, and 50 error statuses differ; every result bit and detail name matches. C documentation defines positions including length parameters, while wasm PARAMS omits them and sometimes reorders parameters. An unset RICEMATH_DIAMOND_RESULTS fails explicitly in 0.06 seconds. The full gate is running; a correction needs owner-authorized changes outside the test-only scope.
