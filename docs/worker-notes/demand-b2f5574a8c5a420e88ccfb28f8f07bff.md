I will check the gate and its setup against the repository rules.
I will fetch all repository Cargo.lock dependencies before offline checks.
I will test prerequisite coverage and run the full project gate.
Changes will stay in workflow files, plus this required work record.
The new setup coverage test failed on missing maturin before the fix. All 62 prerequisite tests now pass. Setup fetches every tracked lockfile and adds wheel, MATLAB, Excel and XLL prerequisites. Next I will run the offline gate.
The gate passed workflow checks and Rust clippy. Setup coverage includes all tracked lockfiles. I am checking exact version pins and missing-tool regression cases while the gate builds.
All 95 prerequisite cases pass, including removal of each package, Go tool and target, and removal of each manifest fetch. Node is now pinned to 22.22.1 in both gate workflows. The full gate has reached Rust tests.
Coverage now checks that each removal names the missing prerequisite. Wine includes its command wrapper. The local system is Ubuntu 26.04; its apt versions cannot establish valid fixed package versions for Ubuntu 24.04. I will not copy those versions into setup.
Workspace tests and validation passed. The gate is building no_std tests. Exact Ubuntu 24.04 apt pins need package metadata that is not available offline; current setup retains distribution package selection until those versions can be verified.
All 95 prerequisite tests still pass. The checks distinguish package installs from fetches and verify the full required Rust target list. No gate step or library code was changed.
The no_std tests passed. Rust documentation checks are running. All new source files remain under the authorized workflow folder; the required work record is the only added document.
- 2026-12-14T18:56:36Z launcher: no commit for 62 s; 433 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .github/workflows/release.yml, docs/worker-notes/demand-b2f5574a8c5a420e88ccfb28f8f07bff.md.
The offline gate is still running. I am waiting for its next checks before handover.
The offline gate is still running. I am waiting for its next checks before handover.
Python tests, wheel replay, C checks and early Go checks passed. Staticcheck stopped because its default cache is read-only in the sandbox. I will rerun the unchanged gate with XDG_CACHE_HOME under target/.
The gate rerun is active with a writable cache. I am checking its result before handover.
The gate rerun is active with a writable cache. I am checking its result before handover.
The rerun passed Go lint, race tests and cross builds. The standalone Go check then stopped because git archive output was not a tar archive. I will check this read-only command without weakening the gate.
Read-only checks confirmed that the launcher Git wrapper corrupts the tar checksum; /usr/bin/git produces a valid archive with 57 members. I will rerun with the system Git for reads and the writable cache. No Git writes are used.
The gate is running with system Git reads and a writable cache. No repository check was skipped or changed.
The gate is running with system Git reads and a writable cache. No repository check was skipped or changed.
The gate is running with system Git reads and a writable cache. No repository check was skipped or changed.
The gate is running with system Git reads and a writable cache. No repository check was skipped or changed.
All checks through XLL compilation and lint passed. Wine could not create its socket under the read-only runtime directory. I will test the final harness with XDG_RUNTIME_DIR in /tmp, then rerun the full gate with the same environment.
Pinned workflow tools: Rust 1.100.1 with clippy and rustfmt; Node 22.22.1; Go 1.26.11. Rust targets: thumbv7em-none-eabihf, wasm32-unknown-unknown, x86_64-pc-windows-gnu.
Pinned npm tools: TypeScript 5.9.3, ESLint 9.39.5, typescript-eslint 8.74.0, Prettier 3.10.1, @types/node 22.20.7.
Pinned Python tools: ruff 0.17.6, pytest 9.2.0, maturin 1.16.0, setuptools 78.1.1, wheel 0.46.3, miss_hit 0.9.44.
Pinned Go tools: gofumpt 0.8.0, goimports 0.31.0, staticcheck 0.8.2, golangci-lint 2.15.0. All tracked Cargo.lock files are fetched with --locked.
Ubuntu apt packages still need exact verified pins: binutils, build-essential, clang-tidy, cppcheck, libffi-platypus-perl, libperl-critic-perl, libtest2-suite-perl, perltidy, python3-venv, octave, liboctave-dev, gcc-mingw-w64-x86-64, wine, wine64. I will request Ubuntu 24.04 package metadata as offline input.
Final validation: 95 prerequisite tests pass; bash and Node syntax checks pass; diff check passes. The full gate reached the last Wine harness after passing every earlier check. It did not reach GATE GREEN because the Wine socket directory is read-only, including with XDG_RUNTIME_DIR set to /tmp. No gate step was weakened. Remaining work is verified apt pins and a final gate run in an environment where Wine can create its socket.
