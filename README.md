# ricemath-diamond

This crate calculates diamond-norm distances between quantum channels, and bounds on the diamond norm from a Choi matrix.
It is for engineers and scientists who compare quantum gates and noise models in Rust.
It uses closed forms for unitary eigenphases, Pauli-diagonal formulas, Helstrom discrimination and the cyclic complex Jacobi method.
It also calculates Pauli twirls and the average gate fidelity.

- `no_std` support: disable the default `std` feature.
- No allocation: results go into slices that you supply.
- No unsafe code in the Rust crate.
- Works with `f32` and `f64`.
- The same bits on every platform: all transcendental math goes through `libm`, the only dependency.

## Install

```sh
cargo add ricemath-diamond
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-diamond = "0.1"
```

For `no_std`, set `default-features = false` on this dependency.

## Example

This example compares the identity channel with a T gate. Put the code in a
function that returns `Result<(), ricemath_diamond::Error>`:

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

The distance is `||Phi - Psi||_diamond`. It has no factor of one half.
For two channels with equal probability, the best success probability is `(1 + distance / 2) / 2`.
General maps get two-sided bounds. This release has no SDP solver.

## What you can calculate

Use the [guide index and question map](docs/guide/index.md) to find the function that you need.

- [Compare unitary quantum gates by diamond distance](docs/guide/unitary-channel-diamond-distance.md), from eigenphases or from two qubit matrices.
- [Compare Pauli and depolarizing noise](docs/guide/pauli-depolarizing-diamond-distance.md), with diagonal Pauli transfer matrices.
- [Make Choi matrices from Kraus operators](docs/guide/choi-matrix-from-kraus-operators.md) and trace out the output system.
- [Bound the diamond norm of a channel from its Choi matrix](docs/guide/diamond-norm-bounds-from-choi-matrix.md), with lower bounds at an input that you select.
- [Calculate Hermitian eigenvalues, matrix norms and square roots](docs/guide/hermitian-eigenvalues-and-matrix-norms.md).
- [Distinguish quantum states and unitary channels](docs/guide/helstrom-state-and-channel-discrimination.md) with a prior probability.
- [Calculate Pauli twirls and average gate fidelity](docs/guide/pauli-twirl-and-average-gate-fidelity.md).

## Functions

This table lists each free function that [the crate root](src/lib.rs) re-exports.
Quantum states, channels, coefficients, norms, distances and probabilities have no units.
Eigenvalues and matrix norms have the units of the input matrix.
A matrix square root has the square root of those units. Phases are in radians.
Dimensions and qubit counts are counts.
A function with a matrix output writes it to a slice that you supply, and returns `Result<(), Error>`.
A function with a scalar or bound result also returns `Result`.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `hermitian_eigenvalues` | Eigenvalues (matrix units) | `d`, Hermitian `a` (matrix units) | Ascending order; cyclic complex Jacobi method. |
| `hermitian_eigen` | Eigenvalues (matrix units), eigenvectors (dimensionless) | `d`, Hermitian `a` (matrix units) | Eigenvectors are columns of a row-major matrix. |
| `psd_sqrt` | Matrix square root (sqrt of matrix units) | `d`, positive semidefinite `a` (matrix units) | Small eigenvalues use the cutoff below. |
| `unitary_diamond_from_phases` | Diamond distance (dimensionless) | Eigenphases of `U^dagger V` (rad) | Shortest arc on the unit circle; you supply the phases. |
| `unitary_diamond_qubit` | Diamond distance (dimensionless) | Two qubit unitaries (dimensionless) | Closed form from two matrices. |
| `pauli_diagonal_diamond` | Diamond norm (dimensionless) | `n`, Pauli coefficients `c` (dimensionless) | Sum of absolute coefficients; 1 to 4 qubits. |
| `pauli_channel_diamond` | Diamond distance (dimensionless) | `n`, probabilities `p`, `q` (dimensionless) | Sum of absolute differences; 1 to 4 qubits. |
| `qubit_ptm_diamond` | Diamond distance (dimensionless) | Two Pauli transfer diagonals (dimensionless) | Three entries each: X, Y, Z; diagonal channels only. |
| `depolarizing_diamond` | Diamond distance (dimensionless) | `d`, strengths `p`, `q` (dimensionless) | Convention: `rho -> (1-p) rho + p Tr(rho) I/d`. |
| `trace_norm` | Trace norm (matrix units) | `d`, Hermitian `a` (matrix units) | Sum of absolute eigenvalues. |
| `operator_norm` | Operator norm (matrix units) | `d`, Hermitian `a` (matrix units) | Largest absolute eigenvalue. |
| `helstrom_success` | Success probability (dimensionless) | `d`, prior, states `rho`, `sigma` (dimensionless) | Helstrom state discrimination; you make sure that the states are physical. |
| `choi_from_kraus` | Choi matrix (dimensionless for a channel) | `d_in`, `d_out`, Kraus operators (dimensionless) | Consecutive row-major `d_out` by `d_in` blocks. |
| `choi_of_unitary` | Choi matrix (dimensionless) | `d`, unitary `u` (dimensionless) | Requires `d*d <= MAX_DIM`. |
| `choi_output_trace` | Output partial trace (input matrix units) | `d_in`, `d_out`, Choi matrix (matrix units) | For a trace-preserving map, the result is the identity. |
| `diamond_bounds` | `DiamondBounds { lower, upper }` (dimensionless) | Dimensions, Hermitian Choi matrix (dimensionless) | The bounds are equal for Pauli-diagonal maps. |
| `diamond_distance_bounds` | Distance bounds (dimensionless) | Dimensions, two Hermitian Choi matrices (dimensionless) | Applies the bounds to the difference. |
| `diamond_lower_at` | Norm lower bound (dimensionless) | Dimensions, Choi matrix, reference state `sigma` (dimensionless) | Allows entangled inputs; `sigma = I/d_in` gives the basic lower bound. |
| `diamond_lower_product` | Norm lower bound (dimensionless) | Dimensions, Choi matrix, normalized ket (dimensionless) | Uses a pure product input. |
| `unitary_discrimination_from_phases` | Success probability (dimensionless) | Prior (dimensionless), eigenphases (rad) | Best discrimination of two unitary channels. |
| `unitary_discrimination_qubit` | Success probability (dimensionless) | Prior, two qubit unitaries (dimensionless) | Matrix form of unitary channel discrimination. |
| `pauli_twirl` | Pauli probabilities (dimensionless) | `n`, channel Choi matrix (dimensionless) | One or two qubits; Pauli order I, X, Y, Z. |
| `average_gate_fidelity` | Average gate fidelity (dimensionless) | `d`, channel Choi matrix (dimensionless) | Against the identity; this meaning requires a trace-preserving channel. |

## Errors and number types

Each function returns the non-exhaustive [Error](src/error.rs) enum when it fails.

- `Error::InvalidInput { name, reason }` names the first invalid argument, in signature order.
  Causes: invalid dimensions or slice lengths, non-finite entries, a failed Hermitian or unitary check, or a parameter outside its range.
- `Error::NoValue { reason }` means that an eigen decomposition did not converge in 64 Jacobi sweeps.
  This error can come from norms, square roots, bounds, input witnesses and state discrimination.
- The closed-form unitary and Pauli functions, Choi construction, partial trace, twirl and average fidelity give input errors only.

Matrices are row-major `Complex<T>` slices. `MAX_DIM = 16`, and dimensions are in `1..=MAX_DIM`.
A Choi matrix requires `d_in*d_out <= MAX_DIM`.
It uses the input-first index `i*d_out + a`, with `J = sum_ij |i><j| tensor Phi(|i><j|)`.
Input slices have the exact documented lengths.
Output slices need at least the required length. Extra entries do not change.
Twirling accepts 1 or 2 qubits. Average gate fidelity accepts `d` in `1..=4`.

Hermitian checks accept differences up to `64*eps*m`. Here `m` is the largest absolute real or imaginary component.
The calculation then reads the lower triangle and the real diagonal.
Unitary checks use the tolerance `2^-12`.
`psd_sqrt` and `diamond_lower_at` set eigenvalues in `[-c,c]` to zero, with `c = 8*d*eps*max|lambda|` for the decomposed matrix.
Values below `-c` are errors.
`diamond_lower_at` checks trace one and positivity.
`diamond_lower_product` checks that the ket norm is one, with the tolerance `2^-12`.

You are responsible for the other physical conditions:

- `helstrom_success` checks Hermiticity, but not positivity or trace.
- Each Pauli channel weight must be in `[0,1]`. The crate does not check their sum.
- PTM diagonals and depolarizing strengths must only be finite.
- The crate does not check Kraus inputs for trace preservation.
- Choi bounds, twirl and fidelity do not prove that a channel is physical.

[The specifications](spec/) give the checks of each function.

The sealed `Float` trait supports `f32` and `f64`.
Select one with an input suffix, for example `0.0_f32` or `0.0_f64`.
Matrix entries use `Complex<f32>` or `Complex<f64>`.
The library allocates no memory. It uses output slices that you supply and work arrays on the stack.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers all 23 functions.
It has 317 rows for each float type: 79 expected errors and 238 route X comparisons.

- Route O uses mpmath at 60 digits. The independent route S checks it when the fixtures are generated.
- Route X uses numpy float64. Route P tests mathematical properties ([routes and rules](PLAN.md#sources-and-validation-routes)).

Fixture bounds are `k*eps*scale`, with `k` and scale for each row.
`eps` is `2^-52` for f64 and `2^-23` for f32.
These bounds check the fixture cases. They are not general error guarantees.
The `worst` value of the report is in `eps*scale` units, and `k` is the largest fixture factor of a function.
The maxima are 9.549 / 128 for f64 and 7.634 / 64 for f32. The report gives the values for each function.
Route X is a coarse comparison, not an independent SDP solution. The report has no comparison with an SDP solver.

## Other languages

### Python

The package `python/pyrmathdiamond/` calls the C library through standard-library `ctypes`.
The PyPI package is `pyrmathdiamond` (`pip install pyrmathdiamond`); see [docs/python.md](docs/python.md).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library over the Rust crate (`capi/`). It uses `unsafe` only at the C boundary.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with the C library ABI and an ES module wrapper for Node and browsers.
Install it from npm with `npm install @ricemath/diamond` (npm page: https://www.npmjs.com/package/@ricemath/diamond).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `diamond`, standard library only, `float32` and `float64`).
Status: complete, not yet published.
Install: `go get ricemath.com/diamond@latest`. Documentation: https://pkg.go.dev/ricemath.com/diamond. See also [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Diamond`).
Status: partial. It has no document yet. See [the perl folder](perl/).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly module. It exposes `f64` only.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL)

The repository of this crate also contains a native XLL add-in for 64-bit Excel for Windows over the C library.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these citations with `read: none` and `locator: missing`.
No source text was read for the formulas.

- J. Watrous, *The Theory of Quantum Information*: diamond norm, Choi representation, and semidefinite programs.
- M. A. Nielsen and I. L. Chuang, *Quantum Computation and Quantum Information*: Pauli twirl and gate fidelity.
- C. W. Helstrom, *Quantum Detection and Estimation Theory*: state and unitary-channel discrimination.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: Jacobi eigenvalue method.

The specs also cite mpmath 1.4.1 (BSD-3-Clause), `read: none`, with the locator
"routes O and S of the generator; documentation only".
mpmath and numpy 2.5.5 (BSD-3-Clause) supplied oracle values. Their source was not read to write the Rust code.
[Provenance](PROVENANCE.md) and [NOTICE](NOTICE) record these uses.
They also record the shared seed files from ricemath-qinfo (MIT OR Apache-2.0, same copyright holder).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
