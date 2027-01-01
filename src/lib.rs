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
//! The crate has 37 public numerical functions (the spec inventory in `spec/`). Of these, 23 are
//! available at the crate root; all 37 are available through their public modules.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Arithmetic precision: a general algorithm runs in the float type `T` of the caller (`f32`
//! or `f64`), with no hidden widening. The rule "compute in `f64`, then round" applies only
//! where a published `f64` coefficient is used; a function without such a coefficient does not
//! claim it. Citation metadata in `spec/*.yaml` is literal: `read: none` and a locator of
//! `missing` mean that the source was not read, and no document claims otherwise.
//!
//! The validation report in `docs/validation-report.json` records fixture replay results
//! for both float types.
//!
//! Each function module can be used through the root path:
//!
//! ```
//! use ricemath_diamond as diamond;
//! let one = [diamond::Complex::real(1.0_f64)];
//! let mut choi = [diamond::Complex::zero()];
//! diamond::choi_of_unitary(1, &one, &mut choi).unwrap();
//! assert!(diamond::trace_norm(1, &choi).unwrap() > 0.0);
//! assert!(diamond::depolarizing_diamond(2, 0.0_f64, 0.0).unwrap().abs() < 1e-15);
//! let bounds = diamond::diamond_bounds(1, 1, &choi).unwrap();
//! assert!((bounds.upper - bounds.lower).abs() < 1e-15);
//! assert!(diamond::diamond_lower_at(1, 1, &choi, &one).unwrap() > 0.0);
//! assert!(diamond::unitary_discrimination_from_phases(0.5_f64, &[0.0]).unwrap() > 0.0);
//! assert!((diamond::average_gate_fidelity(1, &choi).unwrap() - 1.0).abs() < 1e-15);
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`; each result that is a number has the same bits on every platform, while the sign and payload of a NaN can differ.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod complex;
mod error;
mod float;
mod matrix;
mod number;
mod numeric_slope;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
mod types;

pub mod batch;
pub mod bounds;
pub mod choi;
pub mod discrim;
pub mod eigen;
pub mod norms;
pub mod pauli;
pub mod twirl;
pub mod uncertain;
pub mod unitary;
pub mod witness;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{DiamondBounds, MAX_DIM};

pub use batch::BatchError;
pub use bounds::{diamond_bounds, diamond_distance_bounds};
pub use choi::{choi_from_kraus, choi_of_unitary, choi_output_trace};
pub use discrim::{unitary_discrimination_from_phases, unitary_discrimination_qubit};
pub use eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
pub use norms::{helstrom_success, operator_norm, trace_norm};
pub use pauli::{
    depolarizing_diamond, pauli_channel_diamond, pauli_diagonal_diamond, qubit_ptm_diamond,
};
pub use twirl::{average_gate_fidelity, pauli_twirl};
pub use unitary::{unitary_diamond_from_phases, unitary_diamond_qubit};
pub use witness::{diamond_lower_at, diamond_lower_product};

/// The crate version, from `Cargo.toml`.
///
/// Units, range and layout: no units; the semantic version text `MAJOR.MINOR.PATCH` of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.2.0");
    }
}
