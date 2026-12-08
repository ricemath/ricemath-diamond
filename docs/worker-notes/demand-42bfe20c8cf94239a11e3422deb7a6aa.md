# DIAMOND-CROSS-2-MUTANTS-5-DISCRIM-UNITARY worker notes

Plan: phase_searches_terminate re-executes the test binary as a child process. Under qemu-user the child
is a foreign-arch binary started by the host kernel (binfmt), not by the runner with its `-L` sysroot, so
the child loader is missing and qemu exits 255. The library math is not the cause.
Fix: run the phase checks on a worker thread and wait with `recv_timeout` (2 s) instead of a child process.
- Cross runs (s390x, aarch64, riscv64gc under qemu with -L) and host: mutants_5_discrim_unitary 8/8 pass. Running gate next.
- 2026-12-08T05:50:24Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:51:25Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:52:25Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:53:26Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:54:26Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:55:28Z launcher: no commit for 61 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:56:29Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- 2026-12-08T05:57:29Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/worker-notes/demand-42bfe20c8cf94239a11e3422deb7a6aa.md, tests/mutants_5_discrim_unitary.rs.
- tools/gate.sh rc=0, last line GATE GREEN. Done; no library code or fixture changed.
