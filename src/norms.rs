//! The trace norm and the operator norm of a Hermitian matrix, and the Helstrom success
//! probability of telling two states apart.
//!
//! Status: implemented. Row `TRACE-AND-OPERATOR-NORMS` writes this module and its test file
//! `tests/norms.rs`, and sets `status: implemented` in `spec/norms.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn trace_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
//! pub fn operator_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
//! pub fn helstrom_success<T: Float>(d: usize, prior: T, rho: &[Complex<T>], sigma: &[Complex<T>]) -> Result<T, Error>
//! ```

//!
//! Meaning: `||A||_1 = sum_k |lambda_k|`, `||A||_op = max_k |lambda_k|` for the eigenvalues of
//! the Hermitian `A`; `P = (1 + ||w rho - (1 - w) sigma||_1) / 2` is the best probability to
//! name the right state when `rho` comes with the prior `w` and `sigma` with `1 - w`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_dim`, `"d"`); `a`, `rho`, `sigma` Hermitian with `d * d` finite entries
//! (`check_hermitian`, with their names; the states are not checked for trace or sign); `prior`
//! finite in `[0, 1]` (else `invalid("prior", ..)`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! lambda = crate::eigen::eigen_lower(d, a, values, None, work)   (ascending)
//! trace_norm:       s = sum_k |lambda_k|  (k ascending, one term after the other)
//! operator_norm:    max(|lambda_0|, |lambda_{d-1}|)
//! helstrom_success: m_ij = herm_at(rho, d, i, j).scale(w) - herm_at(sigma, d, i, j).scale(1 - w)
//!                   for all i, j; t = trace norm of m (as above); result min(1, (1 + t) * 0.5)
//! ```

use crate::eigen::{cutoff, eigen_lower};
use crate::error::{PHYSICAL_TOL, check_dim, check_hermitian, invalid};
use crate::matrix::{get, get_real, herm_at, prefix_mut, set};
use crate::{Complex, Error, Float, MAX_DIM};

/// Gives the total size of a Hermitian matrix: the sum of the absolute values of its eigenvalues.
/// Use it to measure how far apart two states are.
///
/// The trace norm `sum_k |lambda_k|` of the Hermitian matrix `a`.
///
/// # Usage
///
/// Use for the sum of absolute eigenvalues; use [`operator_norm`] for their largest modulus.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries.
/// Hermiticity is checked within `64 eps` times the largest real or imaginary component.
/// Only the lower triangle and real diagonal are then used; no eigenvalue cutoff is applied.
/// The result has the units of `a`. Negative eigenvalues contribute positively;
/// this is not the trace, and a general non-Hermitian matrix is not accepted.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; then for `a` with a length
/// other than `d * d`, a non-finite entry, or failed Hermiticity check.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, trace_norm};
/// let a = [Complex::real(-3.0_f64)];
/// assert_eq!(trace_norm(1, &a).unwrap().to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`operator_norm`] takes the largest absolute eigenvalue and not the sum. [`helstrom_success`]
/// applies this norm to a weighted difference of two states, and [`crate::diamond_bounds`] uses it
/// for its lower limit. The [trace distance](https://en.wikipedia.org/wiki/Trace_distance) of two
/// states is half of this norm of their difference.
///
/// # See also
///
/// - [`operator_norm`]: takes the largest modulus.
/// - [`helstrom_success`]: uses a weighted state difference.
///
/// # References
///
/// - Method: `docs/methods/norms.md#trace_norm`.
/// - No outside source: the method is a definition or is derived here.
pub fn trace_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    trace_lower(d, a)
}

/// Gives the largest size by which a Hermitian matrix can stretch a vector: the biggest absolute
/// eigenvalue. Use it when you need the worst case and not the total.
///
/// The operator norm `max_k |lambda_k|` of the Hermitian matrix `a`.
///
/// # Usage
///
/// Use for the largest absolute eigenvalue; use [`trace_norm`] for their sum.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries.
/// Hermiticity is checked within `64 eps` times the largest real or imaginary component.
/// Only the lower triangle and real diagonal are then used; no eigenvalue cutoff is applied.
/// The result has the units of `a`. It is not the largest signed eigenvalue;
/// a general non-Hermitian matrix is not accepted.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; then for `a` with a length
/// other than `d * d`, a non-finite entry, or failed Hermiticity check.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, operator_norm};
/// let a = [Complex::real(-3.0_f64)];
/// assert_eq!(operator_norm(1, &a).unwrap().to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`trace_norm`] adds the absolute eigenvalues instead. [`crate::hermitian_eigenvalues`] returns
/// the signed list. See [operator norm](https://en.wikipedia.org/wiki/Operator_norm).
///
/// # See also
///
/// - [`trace_norm`]: sums absolute eigenvalues.
/// - [`crate::hermitian_eigenvalues`]: returns the signed spectrum.
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `a` is `d * d` row-major entries; the
/// result is in `[0, inf)` in the units of `a`.
///
/// # References
///
/// - Method: `docs/methods/norms.md#operator_norm`.
/// - No outside source: the method is a definition or is derived here.
pub fn operator_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    let mut values = [T::ZERO; MAX_DIM];
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, &mut values, None, &mut work)?;
    Ok(get_real(&values, 0)
        .abs()
        .max(get_real(&values, d - 1).abs()))
}

/// Gives the best chance to name the right state when you hold one of two known states. Use it for
/// a measurement test of two states, with your first guess (the prior) as the weight.
///
/// The Helstrom success probability `min(1, (1 + ||w rho - (1-w) sigma||_1) / 2)`.
///
/// # Usage
///
/// Use to distinguish two states; use [`crate::unitary_discrimination_qubit`] for unitary channels.
/// `d` is in `1..=MAX_DIM`; the dimensionless `prior` is finite in `[0, 1]` and weights `rho`.
/// Each state has exactly `d * d` finite, row-major Hermitian entries, checked within
/// `64 eps` times its largest component; only lower triangles and real diagonals are then used.
/// Supply positive semidefinite states of trace one: positivity and trace are not checked.
/// The result is a probability, not a trace distance; equal states still permit choosing
/// the larger prior. Priors zero and one are accepted.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; `prior` non-finite or
/// outside `[0, 1]`; or `rho` or `sigma` with a length other than `d * d`, a non-finite
/// entry, or failed Hermiticity check. Checks follow signature order.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, helstrom_success};
/// let rho = [Complex::real(1.0_f64)];
/// assert_eq!(helstrom_success(1, 0.5, &rho, &rho).unwrap().to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # How it fits
///
/// The formula is the Helstrom formula of [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination). It calls the same
/// norm as [`trace_norm`]. To tell two unitary channels apart, use
/// [`crate::unitary_discrimination_qubit`] or [`crate::unitary_discrimination_from_phases`].
///
/// # See also
///
/// - [`trace_norm`]: returns a norm rather than a probability.
/// - [`crate::unitary_discrimination_qubit`]: distinguishes unitary channels.
///
/// # References
///
/// - Method: `docs/methods/norms.md#helstrom_success`.
/// - Helstrom (1976) Quantum Detection and Estimation Theory; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn helstrom_success<T: Float>(
    d: usize,
    prior: T,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    if !prior.is_finite() || prior < T::ZERO || prior > T::ONE {
        return Err(invalid("prior", "must be finite and in [0, 1]"));
    }
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    let mut buf = [Complex::zero(); MAX_DIM * MAX_DIM];
    let m = prefix_mut("d", &mut buf, d * d)?;
    for i in 0..d {
        for j in 0..d {
            let v =
                herm_at(rho, d, i, j).scale(prior) - herm_at(sigma, d, i, j).scale(T::ONE - prior);
            set(m, i * d + j, v);
        }
    }
    Ok(T::ONE.min((T::ONE + trace_lower(d, m)?) * T::HALF))
}

/// Gives a family of sizes of a Hermitian matrix, set by a number `p` of 1 or more. Use it when the
/// trace norm (`p = 1`) or the operator norm (large `p`) is not the right size.
///
/// The Schatten `p`-norm `(sum_k |lambda_k|^p)^(1/p)` of the Hermitian matrix `a`.
///
/// # Usage
///
/// Use for a norm between the trace norm (`p = 1`) and the operator norm (`p` large).
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries,
/// checked as for [`trace_norm`]. `p` is finite and at least 1. The sum is scaled by the
/// largest `|lambda|`, so a large `p` or a large `a` does not overflow. The result has the
/// units of `a`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; then for `a` with a length
/// other than `d * d`, a non-finite entry, or failed Hermiticity check; then `p` (name `"p"`)
/// non-finite or below 1. [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, norms::schatten_norm};
/// let a = [Complex::real(-3.0_f64)];
/// assert_eq!(schatten_norm(1, &a, 2.0).unwrap().to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`trace_norm`] is the case `p = 1`. [`operator_norm`] is the limit for large `p`. See the
/// [Schatten norm](https://en.wikipedia.org/wiki/Schatten_norm).
///
/// # See also
///
/// - [`trace_norm`]: the case `p = 1`.
/// - [`operator_norm`]: the limit of large `p`.
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `a` is `d * d` row-major entries; `p`
/// is dimensionless in `[1, inf)`; the result is in `[0, inf)` in the units of `a`.
///
/// # References
///
/// - Method: `docs/methods/norms.md#schatten_norm`.
/// - No outside source: the method is a definition or is derived here.
pub fn schatten_norm<T: Float>(d: usize, a: &[Complex<T>], p: T) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    if !p.is_finite() || p < T::ONE {
        return Err(invalid("p", "must be finite and at least 1"));
    }
    let mut values = [T::ZERO; MAX_DIM];
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, &mut values, None, &mut work)?;
    let top = get_real(&values, 0)
        .abs()
        .max(get_real(&values, d - 1).abs());
    if top <= T::ZERO {
        return Ok(T::ZERO);
    }
    let s = values
        .iter()
        .take(d)
        .fold(T::ZERO, |s, v| s + (v.abs() / top).powf(p));
    Ok(top * s.powf(T::ONE / p))
}

/// Tells you how close two quantum states are, as a number from 0 to 1 (squared form). A result of
/// 1 means equal states. Use it to compare a real state with a goal state.
///
/// The squared fidelity `(Tr sqrt(sqrt(rho) sigma sqrt(rho)))^2` of two states.
///
/// # Usage
///
/// Use to compare two density matrices; the result is in `[0, 1]` up to rounding and is not
/// clamped. `d` is in `1..=MAX_DIM`; each state has `d * d` finite, row-major Hermitian
/// entries (checked as for [`trace_norm`]) with real trace within `1/4096` of 1. Small negative
/// eigenvalues of rounding size count as 0; a larger one is an error. This is the squared form,
/// not the root fidelity.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; `rho` or `sigma` (in that order) with a
/// bad length, a non-finite entry, a failed Hermiticity check, or a trace not near 1; `rho`
/// with an eigenvalue below the cutoff `-8 d eps top`; `sigma` when `sqrt(rho) sigma sqrt(rho)`
/// has one. [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, norms::state_fidelity};
/// let rho = [Complex::real(1.0_f64)];
/// assert_eq!(state_fidelity(1, &rho, &rho).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`trace_norm`] measures the distance of the same states, and [`helstrom_success`] gives the
/// chance to tell them apart. See [fidelity of quantum
/// states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`trace_norm`]: bounds the trace distance of the states with this fidelity.
/// - [`helstrom_success`]: the discrimination probability of the same states.
///
/// # References
///
/// - Method: `docs/methods/norms.md#state_fidelity`.
/// - No outside source: the method is a definition or is derived here.
pub fn state_fidelity<T: Float>(
    d: usize,
    rho: &[Complex<T>],
    sigma: &[Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("rho", d, rho)?;
    check_hermitian("sigma", d, sigma)?;
    check_trace("rho", d, rho)?;
    check_trace("sigma", d, sigma)?;
    let mut values = [T::ZERO; MAX_DIM];
    let mut va = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut vb = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut vc = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, rho, &mut values, Some(&mut va), &mut vb)?;
    let c = cutoff(d, top_modulus(d, &values));
    for k in 0..d {
        let v = get_real(&values, k);
        if v < -c {
            return Err(invalid("rho", "has a negative eigenvalue"));
        }
        let root = if v <= c { T::ZERO } else { v.sqrt() };
        crate::matrix::set_real(&mut values, k, root);
    }
    // vb = S = V diag(sqrt) V^dagger.
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                let t = get(&va, i * d + k) * get(&va, j * d + k).conj();
                s = s + t.scale(get_real(&values, k));
            }
            set(&mut vb, i * d + j, s);
        }
    }
    // va = sigma S, vc = S (sigma S).
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + herm_at(sigma, d, i, k) * get(&vb, k * d + j);
            }
            set(&mut va, i * d + j, s);
        }
    }
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + get(&vb, i * d + k) * get(&va, k * d + j);
            }
            set(&mut vc, i * d + j, s);
        }
    }
    eigen_lower(d, &vc, &mut values, None, &mut vb)?;
    let c = cutoff(d, top_modulus(d, &values));
    let mut sum = T::ZERO;
    for k in 0..d {
        let mu = get_real(&values, k);
        if mu < -c {
            return Err(invalid("sigma", "has a negative eigenvalue"));
        }
        sum = sum + mu.max(T::ZERO).sqrt();
    }
    Ok(sum * sum)
}

/// The largest modulus of the first `d` values.
fn top_modulus<T: Float>(d: usize, values: &[T]) -> T {
    values.iter().take(d).fold(T::ZERO, |m, v| m.max(v.abs()))
}

/// Checks `|sum re diag - 1| <= PHYSICAL_TOL`.
fn check_trace<T: Float>(name: &'static str, d: usize, a: &[Complex<T>]) -> Result<(), Error> {
    let tr = (0..d).fold(T::ZERO, |s, i| s + get(a, i * d + i).re);
    if (tr - T::ONE).abs() > T::from_f64(PHYSICAL_TOL) {
        return Err(invalid(name, "must have trace 1"));
    }
    Ok(())
}

/// Sum absolute eigenvalues in ascending eigenvalue order, without a cutoff.
fn trace_lower<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    let mut values = [T::ZERO; MAX_DIM];
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, &mut values, None, &mut work)?;
    Ok(values.iter().take(d).fold(T::ZERO, |s, v| s + v.abs()))
}

#[rustfmt::skip]
#[path = "generated/norms.rs"]
mod forms;
pub use forms::*;
