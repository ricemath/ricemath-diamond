Implement the ARM64 NEON batch kernels using the scalar operation order.
Inspect the existing SIMD dispatch and tests before changing the permitted files.
Require the ARM64 tools in the gate and run focused tests plus the full gate.
The merged work already contains the NEON kernels and mandatory tool checks. Checking ARM64 compilation, QEMU bit equality, and gate policy tests to identify remaining failures.
