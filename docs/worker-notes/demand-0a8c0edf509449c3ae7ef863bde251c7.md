Plan: feature simd, src/simd/x86_64.rs (AVX2 kernels of the 3 batch functions), run-time dispatch in src/batch/kernel.rs, test hook, tests in tests/batch.rs, gate step with --features simd.
Bad lanes go to the scalar function; only valid lanes use AVX2 arithmetic.
Wrote kernel, dispatch, tests, gate step; now fixing clippy errors, then run tests.
- 2026-12-14T20:52:58Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-0a8c0edf509449c3ae7ef863bde251c7.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/x86_64.rs, tests/batch.rs, tools/gate.sh.
- 2026-12-14T20:53:59Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-0a8c0edf509449c3ae7ef863bde251c7.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/x86_64.rs, tests/batch.rs, tools/gate.sh.
- 2026-12-14T20:56:01Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-0a8c0edf509449c3ae7ef863bde251c7.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/x86_64.rs, tests/batch.rs, tools/gate.sh.
Last: all tests and clippy pass; gate lint step R1 conflicts with feature-gated unsafe; wrote NEEDS_OWNER.json.
