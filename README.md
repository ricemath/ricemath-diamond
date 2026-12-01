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

## Status: started, nothing published

The repository is seeded: the shared API, the eigen decomposition, the square root, the exact unitary
distances, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the
other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
