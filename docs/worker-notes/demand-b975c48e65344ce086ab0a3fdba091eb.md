Implement the requested cross-module consistency coverage in tests/consistency.rs.
Read the plan, provenance and existing tests before choosing inputs and tolerances.
Use exact Pauli/unitary inputs and generic helpers for both float types.
Run focused tests and the declared project gate; report any crate fault without changing protected code.
Read the existing PTM, fidelity, copies and bounds properties; chose generated Pauli mixtures and exact diagonal roots of unity for cross-module coverage.
- 2026-12-02T05:34:57Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-b975c48e65344ce086ab0a3fdba091eb.md.
Added all six generic cross-module checks with dyadic mixtures, boundary cases and fixed epsilon tolerances; focused Rust tests are running.
Focused consistency suite passed all seven tests in 0.09 s with unchanged tolerances; starting the full declared gate.
Full gate passed fixture/spec checks, formatting, Clippy and lint checks; workspace tests are compiling. Review confirms only the consistency test and required worker note changed.
Default-feature workspace tests and validation-report comparison passed; the gate is checking no_std tests and documentation next.
Completed all six requested checks for f32 and f64 in 291 lines. Focused suite: seven passed in 0.09 s; full gate exited zero with final line GATE GREEN, including no_std tests and the microcontroller build. No crate faults or tolerance changes; only tests/consistency.rs and this required worker note were changed.
