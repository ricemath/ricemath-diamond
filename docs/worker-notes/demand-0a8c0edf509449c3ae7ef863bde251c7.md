Plan: feature simd, src/simd/x86_64.rs (AVX2 kernels of the 3 batch functions), run-time dispatch in src/batch/kernel.rs, test hook, tests in tests/batch.rs, gate step with --features simd.
Bad lanes go to the scalar function; only valid lanes use AVX2 arithmetic.
Wrote kernel, dispatch, tests, gate step; now fixing clippy errors, then run tests.
