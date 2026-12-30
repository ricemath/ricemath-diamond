# Release notes

## Unreleased

- Review gate: with `SKYBUILD_REVIEW_BASE` set, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step runs the whole gate. The merge gate is unchanged.

## 0.2.0

### Breaking changes

None. The tag `v0.1.2` is not in this clone, so this list compares with the section 0.1.2 below. No public function, type or constant of the crate changed its name, its call or its result.

### Changes

- Perl: the pages give `cpanm Math::RiceMath::Diamond` as the install command; it also installs the C library through Alien::RiceMath, and building from the source is the second way.
- CPAN: each job of `cpan.yml` that calls `cpanm` installs cpanminus and writes `PERL5LIB` (`~/perl5/lib/perl5`) and `~/perl5/bin` to the job environment, because cpanm installs in `~/perl5` when it is not root; `tests/release_workflow_steps.rs` refuses a job without that.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation; the Languages line links them, and `tools/gate.sh` has a step for each language folder.
- R: the package links the static library `libricemath_diamond_capi.a` (then `-ldl -lpthread -lm`) instead of the shared library, so it no longer stores the build folder and `library(ricemathdiamond)` works after that folder is removed. The R page says so. `r/tests/testthat/test-readme-examples.R` runs the R examples of `r/README.md` in order and checks the output shown after each one.
- C library: the shared library is named `libricemath_diamond_capi.so` (Linux) and `@rpath/libricemath_diamond_capi.dylib` (macOS), not the build folder, so a program linked with it starts on another machine. The release workflow checks the name and runs the library from a folder with no build folder.
- Licences: `NOTICE` ends with the licence texts of the crates that the compiled packages contain (libm, the Rust standard library notice and the others). `tools/third_party_notices.py --write` writes that section and the gate runs it with `--check`. The wheel, the npm package and the C archive carry the same `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`; the gate compares them with the root files. `NOTICE` now states that libm is MIT only.
- Wheels: each wheel job of `wheels.yml` stages `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` before `maturin build` (`tools/python/stage_licences.sh`) and checks its wheels before the upload (`tools/python/check_wheel_licences.py`); `tests/wheel_licences.rs` refuses a workflow that skips either call.
- Tests: the `f64` to `f32` rounding test checks a NaN input only as a NaN, because the sign and payload of a NaN from a conversion differ between processors (RISC-V gives 0x7fc00000, x86-64 gives 0xffc00000). Other inputs are still compared by bits, and a direct test checks that a NaN gives a NaN and that -0.0 keeps its sign. No result changed.
- Tests: the gate and the platform run (`release-ci.yml`) test the crate package as a user gets it, unpacked, with no python3, node or git; tests of the repository itself (`bibliography`, `fn_docs`, `package_versions`, `repo_doc_links`, `repo_binding_inventory`) are no longer in the package, and `capi/tests/c_release_workflow.rs` no longer runs on the platforms.
- Perl: `perl/LICENSE` has the full text of the Apache License 2.0 (copied from `LICENSE-APACHE`) in place of the pointer to it, and `perl/t/21-dist.t` checks that both full texts are there.
- CI: the gate workflow runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests, not for each `task/...` branch push; a newer push cancels the older run except for tags and `release/` branches.
- Python: the release workflow builds a source package that needs no built C library, and wheels for free-threaded Python 3.14t (feature `free-threaded`). Both are artifacts named `extra-...`, not on PyPI yet.

- C release: the replay step of `c-release.yml` installs pytest first (`python -m pip install pytest`), and `capi/tests/c_release_workflow.rs` refuses a `$LIB_...` name that is used in the workflow and not defined in its `env:` block.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows), built without fused multiply-add and replayed against the baseline results. The normal archives stay baseline.

- R: the gate builds the package in `r/` into a temporary library and runs its testthat tests. A missing tool is an error. `r/README.md` is now a user page with the install steps, one example with its output, the error classes and every function.

- COBOL: user page `cobol/README.md`, an example, tests of the 14 functions that were not covered (`cobol/test/functions.cob`), and the gate runs all COBOL tests.
- ARM64 NEON kernels for the three batch functions with feature `simd`. Results keep the scalar bits. The gate requires the ARM64 Rust target, cross compiler and QEMU. It checks ARM64 with clippy and runs batch tests with QEMU.

- Cargo feature `simd` (off by default): AVX2 kernels of the three batch functions, chosen at run time, with the same bits as the scalar kernels. The feature needs Rust 1.86 or later. Without the feature no `unsafe` code is compiled.
- Go module `ricemath.com/diamond` v0.1.2: install it with `go get ricemath.com/diamond@v0.1.2`, or build the package `go/` from a checkout (see `docs/go.md`).
- C library `capi/` (static and shared library, no_std build, generated header `capi/include/ricemath_diamond.h`, 23 functions in f64 and f32, error codes that keep no state, error details owned by the caller). Build it from a checkout.
- Perl, MATLAB and Octave, and Excel interfaces: they are in this repository and in no package registry. Build them from a checkout.
## pyrmathdiamond 0.1.2 for Python (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-15
- C library archives 0.1.2: 2026-12-17

## ricemath-diamond 0.1.2 for Rust (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `depolarizing_diamond_batch`, `dephasing_diamond_batch` and `depolarizing_discrimination_batch` compute many lanes in one call. Each lane has the same bits or the same error as one call of the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.

## pyrmathdiamond 0.1.1 for Python (2026-12-11)

- First Python release, on PyPI as `pyrmathdiamond`.
- Python bindings (ctypes) for the 23 functions of the crate root, with a checked example.
- The guide is in `docs/python.md`.

## @ricemath/diamond 0.1.1 for JavaScript and TypeScript (2026-12-12)

- First JavaScript release, on npm as `@ricemath/diamond`.
- WebAssembly module (37 functions in f64 and f32, plain C interface, no import) with a JavaScript wrapper and TypeScript types.
- A Node example.

## ricemath-diamond 0.1.1 for Rust (2026-12-08)

- Version 0.1.1 of the crate on crates.io. The functions are the same as in 0.1.0.

## ricemath-diamond 0.1.0 for Rust (2026-12-07)

First release. Diamond-norm math for `f32` and `f64` without an SDP solver; `no_std`, no allocation, no unsafe code; the only dependency is `libm`.

Shared API: the sealed `Float` trait, `Complex`, `Error`, `DiamondBounds`, `MAX_DIM` and `VERSION`. 23 of the 37 functions are exported at the crate root; all 37 are exported from their modules.

Functions by module:

- `eigen`: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt`.
- `unitary`: `unitary_diamond_from_phases`, `unitary_diamond_qubit`.
- `pauli`: `pauli_diagonal_diamond`, `pauli_channel_diamond`, `qubit_ptm_diamond`, `depolarizing_diamond`.
- `norms`: `trace_norm`, `operator_norm`, `helstrom_success`.
- `choi`: `choi_from_kraus`, `choi_of_unitary`, `choi_output_trace`.
- `bounds`: `diamond_bounds`, `diamond_distance_bounds`.
- `witness`: `diamond_lower_at`, `diamond_lower_product`.
- `discrim`: `unitary_discrimination_from_phases`, `unitary_discrimination_qubit`.
- `twirl`: `pauli_twirl`, `average_gate_fidelity`.

Accuracy: the results are compared with an independent high-precision calculation and with numpy. The validation report is `docs/validation-report.json`.
