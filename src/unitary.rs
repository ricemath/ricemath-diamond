//! The diamond-norm distance of two unitary channels, exactly, from the eigenphases of
//! `W = U^dagger V` (any dimension) or from two qubit unitaries.
//!
//! Status: implemented in the seed (spec `spec/unitary.yaml`). The row of `discrim` uses the
//! crate-internal helpers `half_arc_sine` and `qubit_half_gap`.
//!
//! The quantity: `||U . U^dagger - V . V^dagger||_diamond = 2 sqrt(1 - delta^2)`, where `delta`
//! is the distance from 0 to the convex hull of the eigenvalues `exp(i theta_k)` of
//! `W = U^dagger V` (`PLAN.md`, section "Unitary channels"). When the eigenvalues lie in an arc
//! of length `a < pi`, `delta = cos(a / 2)` and the distance is `2 sin(a / 2)`; else
//! `delta = 0` and the distance is 2. For two eigenvalues the distance is `|lambda_1 -
//! lambda_2|`.
//!
//! Method of `half_arc_sine` (`s = sin(a / 2)`, or 1; `tools/oracle/mirror.py` follows it;
//! `tau = T::from_f64(TAU)`, `pi = T::from_f64(PI)`):
//!
//! 1. Each phase: `r = theta - tau floor(theta / tau)`; `r = 0` when `r >= tau` or `r < 0`.
//! 2. Sort the `r` ascending (insertion sort).
//! 3. The largest gap: first the wrap gap `(x_0 + tau) - x_{n-1}` (index `n - 1`), then the
//!    gaps `x_{k+1} - x_k` for `k` ascending; a gap replaces the best one only when it is
//!    larger.
//! 4. The arc: `a = x_{n-1} - x_0` for the wrap gap; else `a = (x_j + tau) - x_{j+1}`.
//! 5. `s = 1` when `a >= pi`; else `s = sin(a / 2)`.
//!
//! Method of `qubit_half_gap` (`s = |lambda_1 - lambda_2| / 2`): `w_ij = sum_k conj(u_ki)
//! v_kj` (`k` ascending); `e = w_00 - w_11`; `z = e e + 4 (w_01 w_10)`; `s = min(1,
//! sqrt(|z|) / 2)` with `|z|` by `hypot`. The form `(tr W)^2 - 4 det W` cancels when `U` is
//! near `V` (it loses half the digits): the fixture rows of the case `near` reject it.

use core::f64::consts::{PI, TAU};

use crate::complex::Complex;
use crate::error::{Error, check_unitary, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, set_real};
use crate::types::MAX_DIM;

/// Tells you how far apart two perfect gates are, when you know the angles (eigenphases) of the
/// gate ratio `U^dagger V`. A result of 0 means equal gates. A result of 2 means gates that a test
/// can always tell apart.
///
/// The diamond-norm distance `||U . U^dagger - V . V^dagger||_diamond` of two unitary channels,
/// from the eigenphases `theta_k` (radians, any finite values) of `W = U^dagger V`.
///
/// # Usage
///
/// Use when the eigenphases of `U^dagger V` are known; for two qubit matrices directly,
/// use [`crate::unitary_diamond_qubit`]. Supply `1..=MAX_DIM` finite phases in radians,
/// not degrees or eigenvalues. Order and a common phase shift do not change the distance.
/// The dimensionless result is `2 sin(a / 2)` for the shortest enclosing arc `a < pi`,
/// otherwise 2. Its range is `[0, 2]`, without a factor of one half; one or equal phases
/// give 0. Reduction modulo `2 pi` happens in `T`, so error grows with phase magnitude;
/// prefer `f64` to `f32` when large phases must retain small differences.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"phases"` for an empty slice, more than [`MAX_DIM`] phases, or a
/// NaN or infinite phase.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::unitary_diamond_from_phases;
/// // Identity versus a Pauli Z gate: the channels are perfectly distinguishable.
/// let distance = unitary_diamond_from_phases(&[0.0_f64, core::f64::consts::PI]).unwrap();
/// assert_eq!(distance.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`unitary_diamond_qubit`] reads the same distance from two qubit matrices.
/// [`crate::unitary_discrimination_from_phases`] turns the same arc into a success probability with
/// a prior. For channels that are not unitary, use [`crate::diamond_distance_bounds`]. See the
/// [unit circle](https://en.wikipedia.org/wiki/Unit_circle) and the [diamond
/// norm](https://en.wikipedia.org/wiki/Diamond_norm).
///
/// # See also
///
/// - [`crate::unitary_diamond_qubit`]: distance directly from two qubit matrices.
/// - [`crate::unitary_discrimination_from_phases`]: optimal success probability with a prior.
/// - [`crate::diamond_distance_bounds`]: bounds for channels supplied as Choi matrices.
///
/// # References
///
/// - Method: `docs/methods/unitary.md#unitary_diamond_from_phases`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn unitary_diamond_from_phases<T: Float>(phases: &[T]) -> Result<T, Error> {
    check_phases(phases)?;
    Ok(T::TWO * half_arc_sine(phases))
}

/// Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real
/// gate with the goal gate.
///
/// The diamond-norm distance of the unitary channels of the qubit unitaries `u` and `v`
/// (row-major `2 x 2`, 4 entries each): `|lambda_1 - lambda_2|` for the eigenvalues of
/// `W = U^dagger V`, by the form `sqrt(|(w_00 - w_11)^2 + 4 w_01 w_10|)`, at most 2.
///
/// # Usage
///
/// Use for two single-qubit unitary matrices; use [`crate::unitary_diamond_from_phases`]
/// for larger systems when the eigenphases of `U^dagger V` are known. Each row-major slice
/// has exactly 4 finite, dimensionless entries. Every entry of `U^dagger U - I` (and of
/// `V^dagger V - I`) must have modulus at most `2^-12`. Global phases do not affect the
/// result, which lies in `[0, 2]`; it is the diamond norm without a factor of one half.
/// Supply gate matrices, not their Choi matrices. The stable gap formula in the module
/// doc also handles nearly equal gates.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` or `"v"` for a length other than 4, a NaN or infinite entry,
/// or failure of the unitarity check above. `u` is checked before `v`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{unitary_diamond_qubit, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let identity = [one, zero, zero, one];
/// let x = [zero, one, one, zero];
/// // Identity and a bit flip are perfectly distinguishable.
/// let distance = unitary_diamond_qubit(&identity, &x).unwrap();
/// assert_eq!(distance.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`unitary_diamond_from_phases`] gives the same value from the eigenphases, and it works for
/// larger gates. [`crate::unitary_discrimination_qubit`] gives a success probability with a prior.
/// [`crate::choi_of_unitary`] makes a Choi matrix of a gate for the bounds. See [unitary
/// matrix](https://en.wikipedia.org/wiki/Unitary_matrix).
///
/// # See also
///
/// - [`crate::unitary_diamond_from_phases`]: distance from relative eigenphases.
/// - [`crate::unitary_discrimination_qubit`]: optimal success probability with a prior.
/// - [`crate::choi_of_unitary`]: represent a unitary channel as a Choi matrix.
///
/// # References
///
/// - Method: `docs/methods/unitary.md#unitary_diamond_qubit`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn unitary_diamond_qubit<T: Float>(u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error> {
    check_unitary("u", 2, u)?;
    check_unitary("v", 2, v)?;
    Ok(T::TWO * qubit_half_gap(u, v))
}

/// Checks the phases: 1 to [`MAX_DIM`] entries, each finite.
pub(crate) fn check_phases<T: Float>(phases: &[T]) -> Result<(), Error> {
    if phases.is_empty() || phases.len() > MAX_DIM {
        return Err(invalid("phases", "must hold 1 ..= MAX_DIM phases"));
    }
    if phases.iter().all(|p| p.is_finite()) {
        Ok(())
    } else {
        Err(invalid("phases", "each phase must be finite"))
    }
}

/// `sin(a / 2)` for the shortest arc `a` that holds the phases, or 1 when `a >= pi` (the
/// method of the module doc; the caller checked the phases).
pub(crate) fn half_arc_sine<T: Float>(phases: &[T]) -> T {
    let tau = T::from_f64(TAU);
    let n = phases.len().min(MAX_DIM);
    let mut x = [T::ZERO; MAX_DIM];
    for (k, &theta) in phases.iter().take(n).enumerate() {
        let mut r = theta - tau * (theta / tau).floor();
        if r >= tau || r < T::ZERO {
            r = T::ZERO;
        }
        // Insertion sort: shift the larger values up by one.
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
        let g = get_real(&x, k + 1) - get_real(&x, k);
        if g > best {
            best = g;
            at = k;
        }
    }
    let a = if at == n - 1 {
        last - first
    } else {
        (get_real(&x, at) + tau) - get_real(&x, at + 1)
    };
    if a >= T::from_f64(PI) {
        T::ONE
    } else {
        (a * T::HALF).sin()
    }
}

/// `|lambda_1 - lambda_2| / 2` (at most 1) for the eigenvalues of `W = U^dagger V` of two
/// `2 x 2` matrices (the method of the module doc; the caller checked the inputs).
pub(crate) fn qubit_half_gap<T: Float>(u: &[Complex<T>], v: &[Complex<T>]) -> T {
    let w =
        |i: usize, j: usize| get(u, i).conj() * get(v, j) + get(u, 2 + i).conj() * get(v, 2 + j);
    let e = w(0, 0) - w(1, 1);
    let p = w(0, 1) * w(1, 0);
    let z = e * e + p.scale(T::from_u32(4));
    let s = z.re.hypot(z.im).sqrt() * T::HALF;
    s.min(T::ONE)
}

#[rustfmt::skip]
#[path = "generated/unitary.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{
        half_arc_sine, qubit_half_gap, unitary_diamond_from_phases, unitary_diamond_qubit,
    };
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn arcs() {
        assert!(Float::abs(half_arc_sine(&[1.0_f64])) <= 0.0);
        assert!(Float::abs(half_arc_sine(&[0.5_f64, 0.5])) <= 0.0);
        // Three phases spread over more than a half circle: 1.
        let s: f64 = half_arc_sine(&[0.0, 2.1, 4.2]);
        assert!(Float::abs(s - 1.0) <= 0.0);
        // Wrap around 0: -0.1 and 0.1 lie in an arc of 0.2.
        let s: f64 = half_arc_sine(&[0.1, -0.1]);
        assert!(Float::abs(s - Float::sin(0.1_f64)) < 1e-15);
        // The order of the phases does not change the arc.
        let a: f32 = half_arc_sine(&[3.0, 0.5, 1.0]);
        let b: f32 = half_arc_sine(&[1.0, 3.0, 0.5]);
        assert_eq!(a.to_bits(), b.to_bits());
    }

    #[test]
    fn qubit_gap() {
        let one = Complex::<f64>::one();
        let zero = Complex::zero();
        let id = [one, zero, zero, one];
        assert!(Float::abs(qubit_half_gap(&id, &id)) <= 0.0);
        let h = Float::sqrt(0.5_f64);
        let had = [
            Complex::real(h),
            Complex::real(h),
            Complex::real(h),
            Complex::real(-h),
        ];
        // The eigenvalues of H are 1 and -1.
        assert!(Float::abs(qubit_half_gap(&id, &had) - 1.0) < 1e-15);
        let d = unitary_diamond_qubit(&had, &had).unwrap();
        assert!(Float::abs(d) < 1e-15);
    }

    #[test]
    fn input_checks() {
        assert!(matches!(
            unitary_diamond_from_phases::<f64>(&[]),
            Err(Error::InvalidInput { name: "phases", .. })
        ));
        assert!(unitary_diamond_from_phases(&[0.0_f32; 17]).is_err());
        assert!(unitary_diamond_from_phases(&[0.0_f64, f64::INFINITY]).is_err());
        let one = Complex::<f32>::one();
        let zero = Complex::zero();
        let id = [one, zero, zero, one];
        assert!(matches!(
            unitary_diamond_qubit(&id[..3], &id),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        let two = [one, zero, zero, one.scale(2.0)];
        assert!(matches!(
            unitary_diamond_qubit(&id, &two),
            Err(Error::InvalidInput { name: "v", .. })
        ));
    }
}
