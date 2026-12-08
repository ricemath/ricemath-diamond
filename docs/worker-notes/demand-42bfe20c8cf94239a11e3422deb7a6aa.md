# DIAMOND-CROSS-2-MUTANTS-5-DISCRIM-UNITARY worker notes

Plan: phase_searches_terminate re-executes the test binary as a child process. Under qemu-user the child
is a foreign-arch binary started by the host kernel (binfmt), not by the runner with its `-L` sysroot, so
the child loader is missing and qemu exits 255. The library math is not the cause.
Fix: run the phase checks on a worker thread and wait with `recv_timeout` (2 s) instead of a child process.
