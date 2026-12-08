# ricemath-diamond

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 12:34:08 UTC
Development branch: `dev-002`
Commits main..dev-002: 14
Commits to the 500 close: 486

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 87 | 6 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `DIAMOND-MUTANTS-6-EIGEN-WITNESS`
- `DIAMOND-XLL-1-ABI-HEADER-REGISTRATION-HARNESS-AND-GATE`

Last cycle close: dev-001 → dev-002 at 2026-12-06 17:19:52 UTC
<!-- factory-progress:end -->

Compute quantum channel diamond-norm distances and Choi-matrix bounds in Rust for engineers and scientists, using unitary eigenphase closed forms, Pauli-diagonal formulas, Helstrom discrimination, and the cyclic complex Jacobi method.

## What you can compute

Use the [guide index and question map](docs/guide/index.md) to choose a function.

- [Compare unitary quantum gates by diamond distance](docs/guide/unitary-channel-diamond-distance.md), from eigenphases or two qubit matrices.
- [Compare Pauli and depolarizing noise](docs/guide/pauli-depolarizing-diamond-distance.md), including diagonal Pauli transfer matrices.
- [Build Choi matrices from Kraus operators](docs/guide/choi-matrix-from-kraus-operators.md) and trace out the output system.
- [Bound a channel's diamond norm from its Choi matrix](docs/guide/diamond-norm-bounds-from-choi-matrix.md), including lower bounds at a chosen input.
- [Compute Hermitian eigenvalues, matrix norms, and square roots](docs/guide/hermitian-eigenvalues-and-matrix-norms.md).
- [Distinguish quantum states and unitary channels](docs/guide/helstrom-state-and-channel-discrimination.md) with a prior probability.
- [Compute Pauli twirls and average gate fidelity](docs/guide/pauli-twirl-and-average-gate-fidelity.md).

## Install and compare two unitary channels

Release 0.1.0 is prepared but unpublished; `publish = false` remains set.
Until the owner publishes it, use a local checkout. In your application's `Cargo.toml`,
replace the path with the location of this repository:

```toml
[dependencies]
ricemath-diamond = { path = "../ricemath-diamond" }
```

This quick start compares the identity channel with a T gate. Put the code in a
function returning `Result<(), ricemath_diamond::Error>`:

```rust
use ricemath_diamond::{unitary_diamond_from_phases, unitary_discrimination_from_phases};
// Compare the identity channel with a T gate.
let phases = [0.0_f64, core::f64::consts::FRAC_PI_4];
let distance = unitary_diamond_from_phases(&phases)?;
let success = unitary_discrimination_from_phases(0.5, &phases)?;
// Distance is the full diamond norm; the prior is an equal probability.
let half_distance = distance / 2.0;
assert!((0.0..=1.0).contains(&half_distance));
assert!((success - (0.5 + half_distance * 0.5)).abs() < 1e-15);
Ok::<(), ricemath_diamond::Error>(())
```

The distance is `||Phi - Psi||_diamond`, without a factor of one half.
For equally likely channels, the optimal discrimination success probability is
`(1 + distance / 2) / 2`. General maps use two-sided bounds; this release has no SDP solver.

## Find a function by the quantity you need

This index lists every free function re-exported by [the crate root](src/lib.rs).
Quantum states, channels, coefficients, norms, distances, and probabilities here are
dimensionless. Eigenvalues and matrix norms inherit the input matrix's units;
a matrix square root has the square root of those units. Phases are in radians.
Dimensions and qubit counts are counts. Matrix outputs are written to caller slices;
those functions return `Result<(), Error>`. Scalar and bound results also return `Result`.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `hermitian_eigenvalues` | Eigenvalues (matrix units) | `d`, Hermitian `a` (matrix units) | Ascending order; cyclic complex Jacobi method. |
| `hermitian_eigen` | Eigenvalues (matrix units), eigenvectors (dimensionless) | `d`, Hermitian `a` (matrix units) | Eigenvectors are columns of a row-major matrix. |
| `psd_sqrt` | Matrix square root (sqrt of matrix units) | `d`, positive semidefinite `a` (matrix units) | Small eigenvalues use the cutoff below. |
| `unitary_diamond_from_phases` | Diamond distance (dimensionless) | Eigenphases of `U^dagger V` (rad) | Shortest arc on the unit circle; caller supplies phases. |
| `unitary_diamond_qubit` | Diamond distance (dimensionless) | Two qubit unitaries (dimensionless) | Closed form from two matrices. |
| `pauli_diagonal_diamond` | Diamond norm (dimensionless) | `n`, Pauli coefficients `c` (dimensionless) | Sum of absolute coefficients; 1 to 4 qubits. |
| `pauli_channel_diamond` | Diamond distance (dimensionless) | `n`, probabilities `p`, `q` (dimensionless) | Sum of absolute differences; 1 to 4 qubits. |
| `qubit_ptm_diamond` | Diamond distance (dimensionless) | Two Pauli transfer diagonals (dimensionless) | Three entries each: X, Y, Z; diagonal channels only. |
| `depolarizing_diamond` | Diamond distance (dimensionless) | `d`, strengths `p`, `q` (dimensionless) | Convention: `rho -> (1-p) rho + p Tr(rho) I/d`. |
| `trace_norm` | Trace norm (matrix units) | `d`, Hermitian `a` (matrix units) | Sum of absolute eigenvalues. |
| `operator_norm` | Operator norm (matrix units) | `d`, Hermitian `a` (matrix units) | Largest absolute eigenvalue. |
| `helstrom_success` | Success probability (dimensionless) | `d`, prior, states `rho`, `sigma` (dimensionless) | Helstrom state discrimination; caller ensures physical states. |
| `choi_from_kraus` | Choi matrix (dimensionless for a channel) | `d_in`, `d_out`, Kraus operators (dimensionless) | Consecutive row-major `d_out` by `d_in` blocks. |
| `choi_of_unitary` | Choi matrix (dimensionless) | `d`, unitary `u` (dimensionless) | Requires `d*d <= MAX_DIM`. |
| `choi_output_trace` | Output partial trace (input matrix units) | `d_in`, `d_out`, Choi matrix (matrix units) | Trace preservation means the result equals the identity. |
| `diamond_bounds` | `DiamondBounds { lower, upper }` (dimensionless) | Dimensions, Hermitian Choi matrix (dimensionless) | Norm bounds meet for Pauli-diagonal maps. |
| `diamond_distance_bounds` | Distance bounds (dimensionless) | Dimensions, two Hermitian Choi matrices (dimensionless) | Applies the bounds to their difference. |
| `diamond_lower_at` | Norm lower bound (dimensionless) | Dimensions, Choi matrix, reference state `sigma` (dimensionless) | Allows entangled inputs; `sigma = I/d_in` gives the basic lower bound. |
| `diamond_lower_product` | Norm lower bound (dimensionless) | Dimensions, Choi matrix, normalized ket (dimensionless) | Uses a pure product input. |
| `unitary_discrimination_from_phases` | Success probability (dimensionless) | Prior (dimensionless), eigenphases (rad) | Best discrimination of two unitary channels. |
| `unitary_discrimination_qubit` | Success probability (dimensionless) | Prior, two qubit unitaries (dimensionless) | Matrix form of unitary channel discrimination. |
| `pauli_twirl` | Pauli probabilities (dimensionless) | `n`, channel Choi matrix (dimensionless) | One or two qubits; Pauli order I, X, Y, Z. |
| `average_gate_fidelity` | Average gate fidelity (dimensionless) | `d`, channel Choi matrix (dimensionless) | Against the identity; requires a trace-preserving channel for this interpretation. |

## Check inputs, handle errors, and use f32, f64 or no_std

Every function returns the non-exhaustive [Error](src/error.rs) enum on failure.
`Error::InvalidInput { name, reason }` identifies the first invalid argument in
signature order: invalid dimensions, slice lengths, non-finite entries, failed
Hermitian or unitary checks, or a parameter outside its documented range.
`Error::NoValue { reason }` means an eigen decomposition did not converge within
64 Jacobi sweeps. It can propagate through norms, square roots, bounds, input
witnesses, and state discrimination. The closed-form unitary and Pauli functions,
Choi construction and partial trace, twirl, and average fidelity have input errors only.

Matrices use row-major `Complex<T>` slices. `MAX_DIM = 16`; dimensions are in
`1..=MAX_DIM`. A Choi matrix requires `d_in*d_out <= MAX_DIM` and uses input-first
index `i*d_out + a`, with `J = sum_ij |i><j| tensor Phi(|i><j|)`.
Input slices have the exact documented lengths. Output slices need at least the
required length; extra entries remain unchanged. Twirling accepts 1 or 2 qubits;
average gate fidelity accepts `d` in `1..=4`.

Hermitian checks accept discrepancies up to `64*eps*m`, where `m` is the largest
absolute real or imaginary component. Computation then reads the lower triangle
and real diagonal. Unitary checks use tolerance `2^-12`. `psd_sqrt` and
`diamond_lower_at` treat eigenvalues in `[-c,c]` as zero, where
`c = 8*d*eps*max|lambda|` for the matrix being decomposed; values below `-c` are errors.
`diamond_lower_at` checks trace one and positivity; `diamond_lower_product` checks
ket norm one, with normalization tolerance `2^-12`.

Other physical conditions are the caller's responsibility. `helstrom_success`
checks Hermiticity but not positivity or trace. Pauli channel weights are checked
individually in `[0,1]`, but their sum is not checked. PTM diagonals and
depolarizing strengths need only be finite. Kraus inputs are not checked for trace
preservation; Choi bounds, twirl, and fidelity do not certify a physical channel.
See [the specifications](spec/) for each function's checks.

The sealed `Float` trait supports `f32` and `f64`. Select one with an input suffix
such as `0.0_f32` or `0.0_f64`; matrix entries use `Complex<f32>` or `Complex<f64>`.
Disable default features in the dependency declaration (`default-features = false`)
to use `no_std`. The library allocates nothing and uses caller output slices and
stack work arrays. All transcendental math goes through its only dependency, `libm`.

## Understand accuracy and validation

[The validation report](docs/validation-report.json) covers all 23 functions: 317 rows per float type, including 79 expected errors and 238 route X comparisons.
Route O uses mpmath at 60 digits; independent route S checks it during fixture generation. Route X uses numpy float64; route P tests mathematical properties ([routes and rules](PLAN.md#sources-and-validation-routes)).
Fixture bounds are `k*eps*scale`, with row-specific `k` and scale; `eps` is `2^-52` for f64 and `2^-23` for f32. These are checks of the fixture cases, not universal error guarantees.
The report's `worst` is measured in `eps*scale` units, and `k` is the largest fixture factor for a function: maxima are 9.549 / 128 for f64 and 7.634 / 64 for f32. Per-function values remain in the report.
Route X is a coarse comparison, not an independent SDP solution. No comparison with an SDP solver is recorded.

## C library

The C library `capi/` exposes the functions to C with the results of the Rust crate.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `diamond`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The workspace member `wasm/` builds a WebAssembly module of the functions, and `wasm/js/` is an ES module that calls it from Node or a browser.
Both give the results of the Rust crate. They are not published; see [docs/wasm.md](docs/wasm.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md)

## Python

The package `python/pyrmdiamond/` calls the C library through standard-library `ctypes`.
The PyPI package is `pyrmdiamond` (`pip install pyrmdiamond`); see [docs/python.md](docs/python.md).

## Citations and licence

The [specifications](spec/) record these citations with `read: none` and
`locator: missing`: no source text was read for the formulas.

- J. Watrous, *The Theory of Quantum Information*: diamond norm, Choi representation, and semidefinite programs.
- M. A. Nielsen and I. L. Chuang, *Quantum Computation and Quantum Information*: Pauli twirl and gate fidelity.
- C. W. Helstrom, *Quantum Detection and Estimation Theory*: state and unitary-channel discrimination.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: Jacobi eigenvalue method.

The specs also cite mpmath 1.4.1 (BSD-3-Clause), `read: none`, with locator
"routes O and S of the generator; documentation only". mpmath and numpy 2.5.5
(BSD-3-Clause) supplied oracle values; their source was not read to write the Rust
code. [Provenance](PROVENANCE.md) and [NOTICE](NOTICE) record these uses and the
shared seed files from ricemath-qinfo (MIT OR Apache-2.0, same copyright holder).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
Development cycle dev-002 starts from main commit da1b381a274a64adb923eb51f3d9e846646dcd81.
Development cycle dev-003 starts from main commit 5519dbb6c53deadb26755876d12919d4653d6949.
