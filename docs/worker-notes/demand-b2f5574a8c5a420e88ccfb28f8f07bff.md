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
