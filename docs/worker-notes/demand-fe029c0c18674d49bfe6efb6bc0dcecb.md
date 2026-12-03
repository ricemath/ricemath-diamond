I will add Python fixture replay tests using the Rust-produced bit-pattern transcript.
I will preserve fixture sources and compare status, output bits, and error details.
I will expose reusable decoding and single-call helpers for the later thread tests.
I will run focused Python checks and the repository gate, recording counts and timing here.
The transcript contains 37 numbered functions, both precisions, and f64-encoded inputs/results. The gate currently expects the caller to supply the replay environment variable; I will generate the native transcript before invoking it.
Added reusable row decoding, argument translation, output flattening, and per-call comparison helpers. Ruff passes; the first focused replay run exposed a mismatch that I am checking before the gate.
