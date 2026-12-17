DIAMOND-REFACTORY-10-FLOAT: the owner keeps both f64 to f32 cast expects, so no change to src/float.rs or the baseline.
The casts are in `from_f64` and the test `check_rounding` (the packet says `to_f64`, which has no cast).
Plan: add tests/float_lint_expect.rs for the two lint criteria, then run clippy, check_lints and the gate.
- 2026-12-17T05:20:56Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- 2026-12-17T05:21:57Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- 2026-12-17T05:22:58Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- 2026-12-17T05:23:59Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- 2026-12-17T05:25:00Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- 2026-12-17T05:26:01Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: docs/worker-notes/demand-ee294d4a83bb462c93e7b81ae32c53ba.md, tests/float_lint_expect.rs.
- Done: new tests pass, clippy -D warnings and check_lints.py pass, tools/gate.sh is GATE GREEN. Nothing remains.
