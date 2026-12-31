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
use crate::error::{Error, check_dim, check_unitary, invalid};
use crate::float::Float;
use crate::matrix::get_real;
use crate::unitary::{check_phases, half_arc_sine, qubit_half_gap};

/// Tells you the best chance to guess which of two perfect gates you hold, when you know the angles
/// (eigenphases) of the gate ratio `U^dagger V`. Use it with your first guess as the prior.
///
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
/// # How it fits
///
/// [`crate::unitary_diamond_from_phases`] gives the distance from the same arc.
/// [`unitary_discrimination_qubit`] reads two qubit matrices. For two states, use
/// [`crate::helstrom_success`]. See [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
///
/// # See also
///
/// - [`unitary_discrimination_qubit`]: accepts qubit matrices.
/// - [`crate::unitary_diamond_from_phases`]: returns a distance rather than a probability.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#unitary_discrimination_from_phases`.
/// - Helstrom (1976) Quantum Detection and Estimation Theory; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn unitary_discrimination_from_phases<T: Float>(prior: T, phases: &[T]) -> Result<T, Error> {
    check_prior(prior)?;
    check_phases(phases)?;
    Ok(success(prior, half_arc_sine(phases)))
}

/// Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have
/// the two gate matrices.
///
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
/// # How it fits
///
/// [`unitary_discrimination_from_phases`] takes eigenphases and also covers larger gates.
/// [`crate::unitary_diamond_qubit`] gives the distance and not a probability. See [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
///
/// # See also
///
/// - [`unitary_discrimination_from_phases`]: accepts relative eigenphases.
/// - [`crate::unitary_diamond_qubit`]: returns a distance rather than a probability.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#unitary_discrimination_qubit`.
/// - Helstrom (1976) Quantum Detection and Estimation Theory; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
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
/// Gives the distance of two perfect gates when you may use the gate several times in parallel
/// (`copies`). More copies make two close gates easier to tell apart.
///
/// Distance: `2 sin(N a/2)` for `N a < pi`, else 2; `a` is the shortest phase arc.
/// # Usage
/// Supply `1..=MAX_DIM` finite relative eigenphases in radians and a positive copy count.
/// # Errors
/// [`Error::InvalidInput`] for invalid `phases`, then for zero `copies`.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::unitary_diamond_copies_from_phases;
/// assert!(unitary_diamond_copies_from_phases(&[0.0_f64, 1.0], 4).unwrap() > 1.99);
/// ```
/// # How it fits
/// With one copy it is the distance of [`crate::unitary_diamond_from_phases`].
/// [`copies_for_perfect_discrimination`] says how many copies make the distance 2.
/// [`unitary_discrimination_copies_from_phases`] gives the success probability. See the [diamond
/// norm](https://en.wikipedia.org/wiki/Diamond_norm).
/// # See also
/// [`copies_for_perfect_discrimination`], [`unitary_discrimination_copies_from_phases`].
///
/// # References
///
/// - Method: `docs/methods/discrim.md#unitary_diamond_copies_from_phases`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn unitary_diamond_copies_from_phases<T: Float>(phases: &[T], copies: u32) -> Result<T, Error> {
    check_phases(phases)?;
    Ok(T::TWO * copies_sine(phases, copies)?)
}
/// Gives the best chance to guess which of two perfect gates you hold when you may use the gate
/// several times in parallel (`copies`). Use it with your first guess as the prior.
///
/// Optimal success probability with prior `prior` and `copies` parallel channel uses.
/// # Usage
/// Supply a finite prior in `[0, 1]`, finite relative eigenphases in radians, and positive copies.
/// # Errors
/// [`Error::InvalidInput`] for invalid `prior`, then `phases`, then zero `copies`.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::unitary_discrimination_copies_from_phases;
/// assert!(unitary_discrimination_copies_from_phases(0.5_f64, &[0.0, 1.0], 4).unwrap() > 0.99);
/// ```
/// # How it fits
/// For one use, see [`unitary_discrimination_from_phases`]. [`unitary_diamond_copies_from_phases`]
/// gives the matching distance, and [`copies_for_perfect_discrimination`] gives the number of
/// copies for a sure answer. See [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
/// # See also
/// [`unitary_discrimination_from_phases`].
///
/// # References
///
/// - Method: `docs/methods/discrim.md#unitary_discrimination_copies_from_phases`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn unitary_discrimination_copies_from_phases<T: Float>(
    prior: T,
    phases: &[T],
    copies: u32,
) -> Result<T, Error> {
    check_prior(prior)?;
    check_phases(phases)?;
    Ok(success(prior, copies_sine(phases, copies)?))
}
/// Tells you how many parallel uses of a gate you need before two perfect gates are fully
/// distinguishable. Use it to plan a test.
///
/// Smallest positive `N` such that `from_u32(N) * a >= pi` in the input float type.
/// # Usage
/// Supply `1..=MAX_DIM` finite relative eigenphases in radians.
/// # Errors
/// [`Error::InvalidInput`] for phases; [`Error::NoValue`] for zero arc or counts above `u32::MAX`.
/// # Examples
/// ```
/// use ricemath_diamond::discrim::copies_for_perfect_discrimination;
/// assert_eq!(copies_for_perfect_discrimination(&[0.0_f64, 1.0]).unwrap(), 4);
/// ```
/// # How it fits
/// At this count [`unitary_diamond_copies_from_phases`] reaches 2 and
/// [`unitary_discrimination_copies_from_phases`] reaches 1. It fails with `NoValue` for equal
/// gates, where no count is enough, and when the count would be above `u32::MAX`.
/// # See also
/// [`unitary_diamond_copies_from_phases`], [`unitary_discrimination_copies_from_phases`].
///
/// # References
///
/// - Method: `docs/methods/discrim.md#copies_for_perfect_discrimination`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn copies_for_perfect_discrimination<T: Float>(phases: &[T]) -> Result<u32, Error> {
    check_phases(phases)?;
    let a = copies_arc(phases);
    let pi = T::from_f64(core::f64::consts::PI);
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

fn check_unit_values<T: Float>(name: &'static str, a: &[T], len: usize) -> Result<(), Error> {
    if a.len() != len {
        return Err(invalid(name, "has the wrong length"));
    }
    if !a
        .iter()
        .all(|&v| v.is_finite() && v >= T::ZERO && v <= T::ONE)
    {
        return Err(invalid(name, "each entry must be finite and in [0, 1]"));
    }
    Ok(())
}

fn finish<T: Float>(s: T) -> T {
    ((T::ONE + s) * T::HALF).min(T::ONE)
}

/// Gives the best chance to tell two Pauli channels apart, with your first guess as the prior. Use
/// it when two noise models each give a chance for each Pauli error.
///
/// The best success probability to tell two Pauli channels apart, with prior `w = prior` for
/// `p`: `min(1, (1 + sum_k |w p_k - (1 - w) q_k|) / 2)`.
///
/// # Usage
///
/// Use for two Pauli channels of `n` qubits given as probability lists in base-4 Pauli order
/// `I, X, Y, Z`. `prior` is finite in `[0, 1]`; `n` is in `1..=4`; `p` and `q` each have
/// `4^n` finite entries in `[0, 1]`. Sums of the lists are not checked. The result is a
/// dimensionless success probability. Equal channels give the larger prior.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `prior` outside `[0, 1]` or non-finite; then for `n` outside
/// `1..=4`; then for `p` or `q` with a wrong length or an entry outside `[0, 1]`, in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::discrim::pauli_channel_discrimination;
/// let p = pauli_channel_discrimination(0.5_f64, 1, &[1.0, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.0, 0.0])?;
/// assert_eq!(p.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::pauli_channel_diamond`] gives the distance of the same channels.
/// [`depolarizing_discrimination`] and [`qubit_ptm_discrimination`] cover two special forms. See
/// [quantum state discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
///
/// # See also
///
/// - [`depolarizing_discrimination`]: depolarizing channels.
/// - [`qubit_ptm_discrimination`]: qubit transfer diagonals.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#pauli_channel_discrimination`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn pauli_channel_discrimination<T: Float>(
    prior: T,
    n: usize,
    p: &[T],
    q: &[T],
) -> Result<T, Error> {
    check_prior(prior)?;
    if !(1..=4).contains(&n) {
        return Err(invalid("n", "must be in 1..=4"));
    }
    let m = (0..n).fold(1, |m, _| m * 4);
    check_unit_values("p", p, m)?;
    check_unit_values("q", q, m)?;
    let v = T::ONE - prior;
    let mut s = T::ZERO;
    for k in 0..m {
        s = s + (prior * get_real(p, k) - v * get_real(q, k)).abs();
    }
    Ok(finish(s))
}

/// Gives the best chance to tell two depolarizing channels apart, with your first guess as the
/// prior. Use it to plan a test between two noise levels.
///
/// The best success probability to tell two depolarizing channels
/// `rho -> (1 - p) rho + p Tr(rho) I / d` apart, with prior `prior` for the first.
///
/// # Usage
///
/// `prior` is finite in `[0, 1]`; `d` is a dimension in `1..=MAX_DIM`, not a qubit count;
/// `p` and `q` are finite mixing weights in `[0, 1]`. The result is a probability.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `prior`, then `d`, then `p`, then `q`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::discrim::depolarizing_discrimination;
/// let p = depolarizing_discrimination(0.5_f64, 2, 0.5, 0.5)?;
/// assert_eq!(p.to_bits(), 0.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::depolarizing_diamond`] gives the distance of the same channels.
/// [`pauli_channel_discrimination`] covers general Pauli channels. See the [quantum depolarizing
/// channel](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel).
///
/// # See also
///
/// - [`pauli_channel_discrimination`]: general Pauli channels.
/// - [`qubit_ptm_discrimination`]: qubit transfer diagonals.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#depolarizing_discrimination`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn depolarizing_discrimination<T: Float>(prior: T, d: usize, p: T, q: T) -> Result<T, Error> {
    check_prior(prior)?;
    check_dim("d", d)?;
    check_unit_values("p", &[p], 1)?;
    check_unit_values("q", &[q], 1)?;
    let v = T::ONE - prior;
    let f = T::from_usize(d * d);
    let c0 = prior * (T::ONE - p + p / f) - v * (T::ONE - q + q / f);
    let c1 = (prior * p - v * q) / f;
    Ok(finish(c0.abs() + (f - T::ONE) * c1.abs()))
}

/// Gives the best chance to tell two one-qubit Pauli channels apart when you hold them as transfer
/// diagonals, with your first guess as the prior.
///
/// The best success probability to tell two qubit Pauli channels apart, given by the
/// Pauli transfer diagonals `(1, a)` and `(1, b)`, with prior `prior` for the first.
///
/// # Usage
///
/// `prior` is finite in `[0, 1]`; `a` and `b` each have three finite values in `X, Y, Z`
/// order. Probabilities follow `p_I = (1 + x + y + z) / 4` and its sign variants; they are
/// not checked for positivity. The result is a probability.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `prior`, then `a`, then `b` (wrong length or non-finite).
///
/// # Examples
///
/// ```
/// use ricemath_diamond::discrim::qubit_ptm_discrimination;
/// let p = qubit_ptm_discrimination(0.5_f64, &[1.0; 3], &[1.0; 3])?;
/// assert_eq!(p.to_bits(), 0.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`crate::qubit_ptm_diamond`] gives the distance of the same channels.
/// [`pauli_channel_discrimination`] takes probabilities instead. See [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
///
/// # See also
///
/// - [`pauli_channel_discrimination`]: general Pauli channels.
/// - [`depolarizing_discrimination`]: depolarizing channels.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#qubit_ptm_discrimination`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn qubit_ptm_discrimination<T: Float>(prior: T, a: &[T], b: &[T]) -> Result<T, Error> {
    check_prior(prior)?;
    check_finite3("a", a)?;
    check_finite3("b", b)?;
    let v = T::ONE - prior;
    let quarter = T::from_f64(0.25);
    let probs = |l: &[T]| {
        let (x, y, z) = (get_real(l, 0), get_real(l, 1), get_real(l, 2));
        [
            ((T::ONE + x) + y + z) * quarter,
            ((T::ONE + x) - y - z) * quarter,
            ((T::ONE - x) + y - z) * quarter,
            ((T::ONE - x) - y + z) * quarter,
        ]
    };
    let (pa, pb) = (probs(a), probs(b));
    let mut s = T::ZERO;
    for (&x, &y) in pa.iter().zip(pb.iter()) {
        s = s + (prior * x - v * y).abs();
    }
    Ok(finish(s))
}

fn check_finite3<T: Float>(name: &'static str, a: &[T]) -> Result<(), Error> {
    if a.len() != 3 || !a.iter().all(|v| v.is_finite()) {
        return Err(invalid(name, "must have three finite values"));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/discrim.rs"]
mod forms;
pub use forms::*;
