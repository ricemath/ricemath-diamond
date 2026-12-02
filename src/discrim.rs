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

/// Diamond distance of `copies` parallel uses of two unitary channels: `2 s_N`.
/// # Usage
/// Supply `1..=MAX_DIM` finite relative eigenphases in radians and a positive copy count.
/// Here `s_N = sin(N a / 2)` until `N a >= pi`, then one; `a` is the shortest arc.
/// # Errors
/// [`Error::InvalidInput`] for invalid `phases`, then for zero `copies`.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::unitary_diamond_copies_from_phases;
/// assert!(unitary_diamond_copies_from_phases(&[0.0_f64, 1.0], 4).unwrap() > 1.99);
/// ```
/// # See also
/// [`copies_for_perfect_discrimination`], [`unitary_discrimination_copies_from_phases`].
pub fn unitary_diamond_copies_from_phases<T: Float>(phases: &[T], copies: u32) -> Result<T, Error> {
    check_phases(phases)?;
    Ok(T::TWO * copies_sine(phases, copies)?)
}

/// Optimal success probability with prior `prior` and `copies` parallel channel uses.
/// # Usage
/// Supply a finite prior in `[0, 1]`, finite relative eigenphases in radians, and positive copies.
/// Returns `min(1, (1 + sqrt((1 - 2 w)^2 + 4 w (1 - w) s_N^2)) / 2)`.
/// # Errors
/// [`Error::InvalidInput`] for invalid `prior`, then `phases`, then zero `copies`.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::unitary_discrimination_copies_from_phases;
/// assert!(unitary_discrimination_copies_from_phases(0.5_f64, &[0.0, 1.0], 4).unwrap() > 0.99);
/// ```
/// # See also
/// [`unitary_diamond_copies_from_phases`], [`unitary_discrimination_from_phases`].
pub fn unitary_discrimination_copies_from_phases<T: Float>(
    prior: T,
    phases: &[T],
    copies: u32,
) -> Result<T, Error> {
    check_prior(prior)?;
    check_phases(phases)?;
    Ok(success(prior, copies_sine(phases, copies)?))
}

/// Smallest positive `N` such that `from_u32(N) * a >= pi` in the input float type.
/// # Usage
/// Supply `1..=MAX_DIM` finite relative eigenphases in radians. An arc at least pi gives one.
/// Integer conversion and the threshold comparison use `T`, including its rounding.
/// # Errors
/// [`Error::InvalidInput`] for invalid `phases`; [`Error::NoValue`] for a zero arc
/// or when no count through `u32::MAX` satisfies the threshold.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::copies_for_perfect_discrimination;
/// assert_eq!(copies_for_perfect_discrimination(&[0.0_f64, 1.0]).unwrap(), 4);
/// ```
/// # See also
/// [`unitary_diamond_copies_from_phases`], [`unitary_discrimination_copies_from_phases`].
pub fn copies_for_perfect_discrimination<T: Float>(phases: &[T]) -> Result<u32, Error> {
    check_phases(phases)?;
    let a = copies_arc(phases);
    let pi = T::from_f64(core::f64::consts::PI);
    if a >= pi {
        return Ok(1);
    }
    if a <= T::ZERO || T::from_u32(u32::MAX) * a < pi {
        return Err(Error::NoValue {
            reason: "no perfect discrimination within u32 copies",
        });
    }
    let (mut lo, mut hi) = (1, u32::MAX);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if T::from_u32(mid) * a >= pi {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok(lo)
}

fn copies_sine<T: Float>(phases: &[T], copies: u32) -> Result<T, Error> {
    if copies == 0 {
        return Err(invalid("copies", "must be positive"));
    }
    let b = T::from_u32(copies) * copies_arc(phases);
    Ok(if b >= T::from_f64(core::f64::consts::PI) {
        T::ONE
    } else {
        (b * T::HALF).sin()
    })
}

// Steps 1-4 of unitary's arc method, retaining the arc before applying sine.
fn copies_arc<T: Float>(phases: &[T]) -> T {
    use crate::matrix::{get_real, set_real};
    let tau = T::from_f64(core::f64::consts::TAU);
    let n = phases.len();
    let mut x = [T::ZERO; crate::MAX_DIM];
    for (k, &theta) in phases.iter().enumerate() {
        let mut r = theta - tau * (theta / tau).floor();
        if r >= tau || r < T::ZERO {
            r = T::ZERO;
        }
        let mut j = k;
        while j > 0 && get_real(&x, j - 1) > r {
            let prev = get_real(&x, j - 1);
            set_real(&mut x, j, prev);
            j -= 1;
        }
        set_real(&mut x, j, r);
    }
    let first = get_real(&x, 0);
    let last = get_real(&x, n - 1);
    let mut best = (first + tau) - last;
    let mut at = n - 1;
    for k in 0..n - 1 {
        let gap = get_real(&x, k + 1) - get_real(&x, k);
        if gap > best {
            best = gap;
            at = k;
        }
    }
    if at == n - 1 {
        last - first
    } else {
        (get_real(&x, at) + tau) - get_real(&x, at + 1)
    }
}
