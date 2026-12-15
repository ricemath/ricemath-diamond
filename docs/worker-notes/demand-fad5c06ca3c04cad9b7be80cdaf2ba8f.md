Implement the ARM64 NEON batch kernels using the scalar operation order.
Inspect the existing SIMD dispatch and tests before changing the permitted files.
Require the ARM64 tools in the gate and run focused tests plus the full gate.
The merged work already contains the NEON kernels and mandatory tool checks. Checking ARM64 compilation, QEMU bit equality, and gate policy tests to identify remaining failures.
ARM64 clippy and QEMU batch tests passed. Replaced the weak tool-name assertion with missing-target, missing-compiler, missing-emulator, and emulator-selection behavior tests; all seven gate tests pass. Corrected the changelog to say the tools are required.
