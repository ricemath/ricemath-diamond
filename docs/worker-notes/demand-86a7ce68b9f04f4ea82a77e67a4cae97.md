Plan: choose depolarizing_diamond, dephasing_diamond, depolarizing_discrimination (fixed arithmetic, no exp/log).
Write tests/batch.rs, src/batch.rs, src/batch/kernel.rs; export from lib.rs; run tests and gate.
Left out: eigen and norm functions (iterative, early stop), phase functions (sin, cos), Choi builders (matrix output).
Wrote code and tests; focused tests and clippy pass. Next: gate, commit.
