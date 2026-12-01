//! Diamond-norm distances of quantum channels for `f32` and `f64`, without an SDP solver.
//!
//! The diamond norm `||Phi||_diamond` of a map `Phi` is the largest trace norm of
//! `(Phi x I)(rho)` over the states `rho` of the input and a reference system; for two
//! channels it gives the best probability to tell them apart. Its general value needs a
//! semidefinite program. This crate gives the cases that have an exact closed form, and
//! two-sided bounds for every other map:
//!
//! - exact: two unitary channels (from the eigenphases of `U^dagger V`, any dimension, or from
//!   two qubit unitaries); Pauli-diagonal maps (two Pauli channels, two depolarizing
//!   channels); the discrimination of two unitary channels with a prior;
//! - bounds: `||J||_1 / d_in <= ||Phi||_diamond <= lambda_max(Tr_out |J|)` from the Choi
//!   matrix `J` (when the two values meet, they give the norm), and the lower bound of a stated
//!   input state;
//! - the tools for them: the Hermitian eigen decomposition (cyclic complex Jacobi method), the
//!   trace and operator norms, Choi matrices, the Pauli twirl and the average gate fidelity.
//!
//! Every function returns a value or an [`Error`]. The functions are generic over the sealed
//! trait [`Float`]. Matrices are row-major caller slices of [`Complex`] entries, `d x d` with
//! `d` up to [`MAX_DIM`]; a Choi matrix of a map from dimension `d_in` to `d_out` has the index
//! `i d_out + a` (input first).
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`eigen`] and [`unitary`] are written. Each other function module holds
//! the description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_diamond::unitary::unitary_diamond_from_phases`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_diamond::{Complex, unitary_diamond_from_phases, unitary_diamond_qubit};
//! // A T gate against the identity: the eigenphases of T are 0 and pi / 4.
//! let d = unitary_diamond_from_phases(&[0.0_f64, core::f64::consts::FRAC_PI_4]).unwrap();
//! assert!((d - 2.0 * (core::f64::consts::PI / 8.0).sin()).abs() < 1e-15);
//! let (one, zero) = (Complex::one(), Complex::zero());
//! let t = [one, zero, zero, Complex::new(0.5_f64.sqrt(), 0.5_f64.sqrt())];
//! let q = unitary_diamond_qubit(&[one, zero, zero, one], &t).unwrap();
//! assert!((q - d).abs() < 1e-15);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod matrix;
mod types;

pub mod bounds;
pub mod choi;
pub mod discrim;
pub mod eigen;
pub mod norms;
pub mod pauli;
pub mod twirl;
pub mod unitary;
pub mod witness;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use types::{DiamondBounds, MAX_DIM};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
pub use unitary::{unitary_diamond_from_phases, unitary_diamond_qubit};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
