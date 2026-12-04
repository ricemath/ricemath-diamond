I will review the existing mutation tests and report against the assigned packet.
I will keep production code unchanged and add only observable boundary coverage where needed.
I will check mutant-tool availability, use reversible probes if unavailable, and run the project gate.
The existing focused integration and Jacobi-limit tests pass; cargo-mutants is available and reports 958 candidates, with the full gate started independently.
The full mutation baseline failed because /tmp filled during linking; restarted with temporary builds under target and debug information disabled. Added f32 cutoff and one-ulp trace rejection coverage.
