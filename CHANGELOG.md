# Changelog

## Unreleased

- Python package `python/ricemath_diamond/`: ctypes bindings, equal-bit fixture replay and thread tests, checked example and `docs/python.md` (not published; no wheel).

- C library `capi/` (static and shared library, no_std build, generated header `capi/include/ricemath_diamond.h`, 23 functions in f64 and f32, stateless error codes, caller-owned error details, not published).
- WebAssembly module `wasm/` (37 functions in f64 and f32, plain C ABI, no import) and JavaScript wrapper `wasm/js/` with types, Node example and fixture replay in the gate, not published.

## 0.1.0

First release, prepared and not yet published. Diamond-norm math for `f32` and `f64` without an SDP
solver; `no_std`, no allocation, no unsafe code; the only dependency is `libm`.

Shared API: the sealed `Float` trait, `Complex`, `Error`, `DiamondBounds`, `MAX_DIM` and `VERSION`. All
23 of the 37 functions are exported at the crate root; all 37 are exported from their modules.

Functions by module:

- `eigen`: `hermitian_eigenvalues`, `hermitian_eigen`, `psd_sqrt`.
- `unitary`: `unitary_diamond_from_phases`, `unitary_diamond_qubit`.
- `pauli`: `pauli_diagonal_diamond`, `pauli_channel_diamond`, `qubit_ptm_diamond`,
  `depolarizing_diamond`.
- `norms`: `trace_norm`, `operator_norm`, `helstrom_success`.
- `choi`: `choi_from_kraus`, `choi_of_unitary`, `choi_output_trace`.
- `bounds`: `diamond_bounds`, `diamond_distance_bounds`.
- `witness`: `diamond_lower_at`, `diamond_lower_product`.
- `discrim`: `unitary_discrimination_from_phases`, `unitary_discrimination_qubit`.
- `twirl`: `pauli_twirl`, `average_gate_fidelity`.

Checks: fixtures of all 23 functions from an mpmath oracle, an independent mpmath route and numpy
values; property tests; the validation report `docs/validation-report.json` (made by
`examples/validation_report.rs` and compared in the gate); fixture, spec and lint checks in the gate.
