//! The best success probability to tell two unitary channels apart, with a prior, from the
//! eigenphases of `U^dagger V` or from two qubit unitaries. Exact.
//!
//! Status: implemented. Row `UNITARY-DISCRIMINATION` writes this module and its test file
//! `tests/discrim.rs`, and sets `status: implemented` in `spec/discrim.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn unitary_discrimination_from_phases<T: Float>(prior: T, phases: &[T]) -> Result<T, Error>
//! pub fn unitary_discrimination_qubit<T: Float>(prior: T, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Unitary channels"): with the prior `w` for `U` and `1 - w` for
//! `V`, the best success probability is `P = (1 + ||w U.U^dagger - (1 - w) V.V^dagger||_diamond)
//! / 2`, and `||w U.U^dagger - (1 - w) V.V^dagger||_diamond = sqrt((1 - 2 w)^2 + 4 w (1 - w)
//! s^2)` with `s = sqrt(1 - delta^2)` of the module `unitary` (`s = sin(a / 2)`, or 1). The form
//! `sqrt(1 - 4 w (1 - w) delta^2)` cancels when `delta` is near 1: the fixture rows of the case
//! `tiny` reject it.
//!
//! Inputs, checked first in the order of the arguments: `prior` finite in `[0, 1]` (else
//! `invalid("prior", ..)`); `phases` by `crate::unitary::check_phases` (`"phases"`); `u` and `v`
//! by `crate::error::check_unitary` with `d = 2` (`"u"`, `"v"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`):
//!
//! ```text
//! s = crate::unitary::half_arc_sine(phases)   or   crate::unitary::qubit_half_gap(u, v)
//! q = 1 - w; g = w - q; t = (w * q) * (s * s)
//! result = min(1, (1 + sqrt(g * g + t * 4)) * 0.5)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_unitary, invalid};
use crate::float::Float;
use crate::unitary::{check_phases, half_arc_sine, qubit_half_gap};

/// The best success probability to distinguish two unitary channels with prior `w = prior`,
/// from the eigenphases of `U^dagger V`:
/// `min(1, (1 + sqrt((1 - 2 w)^2 + 4 w (1 - w) s^2)) / 2)`.
/// Here `s = sin(a / 2)` for the shortest arc containing the phases, or 1 if `a >= pi`.
///
/// # Usage
///
/// Use when eigenphases of `U^dagger V` are available; use [`unitary_discrimination_qubit`]
/// for two qubit matrices directly. `prior` is finite in `[0, 1]` and weights `U`.
/// `phases` has `1..=MAX_DIM` finite values in radians, not degrees; order is irrelevant.
/// Supply relative-unitary phases, not the phases of `U` and `V` separately.
/// The dimensionless result is a success probability; equal channels give the larger prior,
/// and priors zero and one give one.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `prior` outside `[0, 1]` or non-finite; then for
/// `phases` empty, longer than `MAX_DIM`, or containing a non-finite value.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::unitary_discrimination_from_phases;
/// // Identical channels with equal priors give exactly one half.
/// let p = unitary_discrimination_from_phases(0.5_f64, &[0.0, 0.0]).unwrap();
/// assert_eq!(p.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`unitary_discrimination_qubit`]: accepts qubit matrices.
/// - [`crate::unitary_diamond_from_phases`]: returns a distance rather than a probability.
pub fn unitary_discrimination_from_phases<T: Float>(prior: T, phases: &[T]) -> Result<T, Error> {
    check_prior(prior)?;
    check_phases(phases)?;
    Ok(success(prior, half_arc_sine(phases)))
}

/// The best success probability to distinguish the channels of two qubit unitaries:
/// `min(1, (1 + sqrt((1 - 2 w)^2 + 4 w (1 - w) s^2)) / 2)`, where `w = prior`
/// and `s` is half the eigenvalue gap of `U^dagger V` (at most 1).
///
/// # Usage
///
/// Use for two qubit unitary matrices; use [`unitary_discrimination_from_phases`] for
/// larger dimensions or known relative eigenphases. `prior` is finite in `[0, 1]` and weights `u`.
/// `u` and `v` each have four finite, dimensionless, row-major entries of a `2 x 2` unitary.
/// Each entry of `u^dagger u - I` and `v^dagger v - I` must have modulus at most `2^-12`.
/// The result is a probability, not a diamond distance. A global phase does not
/// change a channel; equal channels give the larger prior, including priors zero and one.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `prior` outside `[0, 1]` or non-finite; then for `u`
/// or `v` with a length other than four, a non-finite entry, or failed unitarity check
/// at tolerance `2^-12`. Checks follow signature order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{Complex, unitary_discrimination_qubit};
/// let id = [Complex::one(), Complex::zero(), Complex::zero(), Complex::one()];
/// // Identical channels: choose the channel with the larger prior, exactly.
/// let p = unitary_discrimination_qubit(0.75_f64, &id, &id).unwrap();
/// assert_eq!(p.to_bits(), 0.75_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`unitary_discrimination_from_phases`]: accepts relative eigenphases.
/// - [`crate::unitary_diamond_qubit`]: returns a distance rather than a probability.
pub fn unitary_discrimination_qubit<T: Float>(
    prior: T,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    check_prior(prior)?;
    check_unitary("u", 2, u)?;
    check_unitary("v", 2, v)?;
    Ok(success(prior, qubit_half_gap(u, v)))
}

fn check_prior<T: Float>(prior: T) -> Result<(), Error> {
    if !prior.is_finite() || prior < T::ZERO || prior > T::ONE {
        Err(invalid("prior", "must be finite and in [0, 1]"))
    } else {
        Ok(())
    }
}

fn success<T: Float>(w: T, s: T) -> T {
    let q = T::ONE - w;
    let g = w - q;
    let t = (w * q) * (s * s);
    ((T::ONE + (g * g + t * T::from_f64(4.0)).sqrt()) * T::HALF).min(T::ONE)
}
