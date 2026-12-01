# ricemath-diamond

Diamond-norm distances of quantum channels in Rust for `f32` and `f64`, without an SDP solver: the exact
distance of two unitary channels (from the eigenphases of `U^dagger V`, or from two qubit unitaries); the
exact distance of Pauli-diagonal maps (Pauli channels, qubit channels by their Pauli transfer diagonal,
depolarizing channels); two-sided bounds of the diamond norm of any Hermiticity-preserving map from its
Choi matrix, which meet when the map is simple; lower bounds at a stated input; the best success
probability to tell two unitary channels apart; and the tools for them (the Hermitian eigen
decomposition, trace and operator norms, Choi matrices, the Pauli twirl, the average gate fidelity).
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all math through
`libm`).

## Status: 0.1.0 prepared, nothing published

All 23 functions of release 0.1 are written (`CHANGELOG.md`). Nothing is on crates.io; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

The general diamond norm needs a semidefinite program; release 0.1 has no solver (`PLAN.md`, "Scope").
Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy in float64, and by properties. Each tolerance is measured for the stated method
and is tight enough that the forms that cancel (`1 - cos^2`, `(tr W)^2 - 4 det W`) fail.

```rust
use ricemath_diamond::{Complex, unitary_diamond_from_phases, unitary_diamond_qubit};

// A T gate against the identity: the eigenphases of T are 0 and pi / 4.
let d = unitary_diamond_from_phases(&[0.0_f64, core::f64::consts::FRAC_PI_4]).unwrap();
// d = 2 sin(pi / 8) = 0.765...
let (one, zero) = (Complex::one(), Complex::zero());
let t = [one, zero, zero, Complex::new(0.5_f64.sqrt(), 0.5_f64.sqrt())];
let q = unitary_diamond_qubit(&[one, zero, zero, one], &t).unwrap(); // the same value
```

Matrices are row-major slices of `Complex<T>`, `d x d` with `d` up to `MAX_DIM = 16`; a Choi matrix of a
map from dimension `d_in` to `d_out` has the index `i d_out + a` (input first) and needs
`d_in d_out <= 16`. The caller gives output slices; work matrices are on the stack.

## Functions

0.1 has no SDP solver: the general diamond norm is given by two-sided bounds (`PLAN.md`, adjustment 1).

The last two columns are `worst / k` from `docs/validation-report.json`: the largest measured error against
the oracle and the largest bound of the function's fixture rows, both in units of `eps * scale` of a row
(`eps = 2^-52` for f64, `2^-23` for f32; `PLAN.md`, C9). The ranges are those of `spec/*.yaml`; an input
outside them gives `Error::InvalidInput`.

| Function | What it gives | Stated range | f64 error / bound | f32 error / bound |
|---|---|---|---|---|
| `hermitian_eigenvalues` | eigenvalues of a Hermitian matrix, ascending | `d` in 1..=16; Hermitian, finite | 1.348 / 32 | 1.563 / 32 |
| `hermitian_eigen` | eigenvalues and eigenvectors of a Hermitian matrix | `d` in 1..=16; Hermitian, finite | 0.822 / 32 | 0.667 / 32 |
| `psd_sqrt` | square root of a positive semidefinite matrix | `d` in 1..=16; no eigenvalue below `-c` (`PLAN.md`, C7) | 3.500 / 32 | 2.721 / 32 |
| `unitary_diamond_from_phases` | distance of two unitary channels from the eigenphases of `U^dagger V` | 1..=16 finite phases | 0.285 / 32 | 2.277 / 32 |
| `unitary_diamond_qubit` | distance of two qubit unitary channels | `u`, `v` 2 x 2, unitary within `2^-12` | 0.500 / 32 | 0.471 / 32 |
| `pauli_diagonal_diamond` | diamond norm of a Pauli-diagonal map | `n` in 1..=4; `4^n` finite coefficients | 0.000 / 32 | 0.915 / 32 |
| `pauli_channel_diamond` | distance of two Pauli channels | `n` in 1..=4; `4^n` values in [0, 1] each | 0.000 / 32 | 1.083 / 32 |
| `qubit_ptm_diamond` | distance of two qubit channels with diagonal Pauli transfer matrices | 3 finite values each | 0.000 / 32 | 0.438 / 32 |
| `depolarizing_diamond` | distance of two depolarizing channels | `d` in 1..=16; `p`, `q` finite | 0.000 / 32 | 0.170 / 32 |
| `trace_norm` | trace norm of a Hermitian matrix | `d` in 1..=16; Hermitian, finite | 1.835 / 32 | 0.929 / 32 |
| `operator_norm` | operator norm of a Hermitian matrix | `d` in 1..=16; Hermitian, finite | 0.935 / 32 | 1.928 / 32 |
| `helstrom_success` | best success probability to tell two states apart | `d` in 1..=16; Hermitian states; prior in [0, 1] | 0.500 / 32 | 0.495 / 32 |
| `choi_from_kraus` | Choi matrix of a map in Kraus form | `d_in d_out <= 16`; one or more finite Kraus operators | 0.289 / 32 | 0.352 / 32 |
| `choi_of_unitary` | Choi matrix of a unitary channel | `d^2 <= 16`; `u` unitary | 0.000 / 32 | 0.259 / 32 |
| `choi_output_trace` | partial trace of a Choi matrix over the output | `d_in d_out <= 16`; finite entries | 0.000 / 32 | 0.172 / 32 |
| `diamond_bounds` | lower and upper bound of the diamond norm of a map | `d_in d_out <= 16`; Hermitian Choi matrix | 9.549 / 128 | 7.634 / 64 |
| `diamond_distance_bounds` | lower and upper bound of the diamond distance of two channels | `d_in d_out <= 16`; Hermitian Choi matrices | 7.071 / 64 | 6.868 / 64 |
| `diamond_lower_at` | lower bound at a reference state `sigma` | `d_in d_out <= 16`; `sigma` a state, trace 1 within `2^-12` | 2.757 / 32 | 2.583 / 32 |
| `diamond_lower_product` | lower bound at a pure product input | `d_in d_out <= 16`; `ket` of norm 1 within `2^-12` | 0.533 / 32 | 0.485 / 32 |
| `unitary_discrimination_from_phases` | best success probability to tell two unitary channels apart, from the eigenphases | prior in [0, 1]; 1..=16 finite phases | 0.313 / 32 | 0.202 / 32 |
| `unitary_discrimination_qubit` | the same for two qubit unitaries | prior in [0, 1]; `u`, `v` unitary within `2^-12` | 0.250 / 32 | 0.347 / 32 |
| `pauli_twirl` | probabilities of the Pauli twirl of a channel | `n` in 1..=2; Hermitian Choi matrix | 0.000 / 32 | 0.141 / 32 |
| `average_gate_fidelity` | average gate fidelity of a channel | `d` in 1..=4; Hermitian Choi matrix | 0.000 / 32 | 0.155 / 32 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
