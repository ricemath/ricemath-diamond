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

use crate::eigen::eigen_lower;
use crate::error::{check_dim, check_hermitian, invalid};
use crate::matrix::{get_real, herm_at, prefix_mut, set};
use crate::{Complex, Error, Float, MAX_DIM};

/// The trace norm `sum_k |lambda_k|` of the Hermitian matrix `a`.
///
/// `d` must be in `1..=MAX_DIM`; `a` must contain exactly `d * d` finite entries
/// and be Hermitian within `64 eps` times its largest component. After validation,
/// only the lower triangle and real diagonal are read. No eigenvalue cutoff is used.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid `d` or `a`, checked in that order,
/// or [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Example
/// ```
/// use ricemath_diamond::{Complex, norms::trace_norm};
/// let a = [Complex::real(-3.0_f64)];
/// assert_eq!(trace_norm(1, &a).unwrap().to_bits(), 3.0_f64.to_bits());
/// ```
pub fn trace_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    trace_lower(d, a)
}

/// The operator norm `max_k |lambda_k|` of the Hermitian matrix `a`.
///
/// `d` must be in `1..=MAX_DIM`; `a` must contain exactly `d * d` finite entries
/// and be Hermitian within `64 eps` times its largest component. After validation,
/// only the lower triangle and real diagonal are read. No eigenvalue cutoff is used.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid `d` or `a`, checked in that order,
/// or [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Example
/// ```
/// use ricemath_diamond::{Complex, norms::operator_norm};
/// let a = [Complex::real(-3.0_f64)];
/// assert_eq!(operator_norm(1, &a).unwrap().to_bits(), 3.0_f64.to_bits());
/// ```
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

/// The Helstrom success probability `min(1, (1 + ||w rho - (1-w) sigma||_1) / 2)`.
///
/// `d` must be in `1..=MAX_DIM` and `prior` (`w`) must be finite in `[0, 1]`.
/// Each matrix must contain exactly `d * d` finite entries and be Hermitian
/// within `64 eps` times its largest component. Trace and positivity are not checked.
/// Only the lower triangles and real diagonals are read after validation.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid arguments, checked in signature order,
/// or [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Example
/// ```
/// use ricemath_diamond::{Complex, norms::helstrom_success};
/// let rho = [Complex::real(1.0_f64)];
/// assert_eq!(helstrom_success(1, 0.5, &rho, &rho).unwrap().to_bits(), 0.5_f64.to_bits());
/// ```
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

/// Sum absolute eigenvalues in ascending eigenvalue order, without a cutoff.
fn trace_lower<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    let mut values = [T::ZERO; MAX_DIM];
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, &mut values, None, &mut work)?;
    Ok(values.iter().take(d).fold(T::ZERO, |s, v| s + v.abs()))
}
