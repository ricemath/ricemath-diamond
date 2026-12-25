//! Two-sided bounds of the diamond norm of a Hermiticity-preserving map from its Choi matrix,
//! and of the diamond distance of two channels.
//!
//! Status: implemented. Row `CHOI-DIAMOND-BOUNDS` writes this module and its test file
//! `tests/bounds.rs`, and sets `status: implemented` in `spec/bounds.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn diamond_bounds<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>]) -> Result<DiamondBounds<T>, Error>
//! pub fn diamond_distance_bounds<T: Float>(d_in: usize, d_out: usize, j1: &[Complex<T>], j2: &[Complex<T>]) -> Result<DiamondBounds<T>, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Bounds"): for the Hermitian Choi matrix `J` (convention of the
//! module `choi`) of a map `Phi`, `||J||_1 / d_in <= ||Phi||_diamond <= lambda_max(Tr_out |J|)`.
//! The lower bound is the maximally entangled input; the upper bound is the feasible point
//! `Y_0 = Y_1 = |J|` of the dual semidefinite program. When the two values meet, they give the
//! norm (for example every Pauli-diagonal map, every map with `d_in = 1`). The distance of two
//! channels uses `J = J1 - J2`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d_in` in `1..=MAX_DIM` (`check_dim`, `"d_in"`); `d_out` in `1..=MAX_DIM`
//! (`check_dim`, `"d_out"`); `d_in * d_out <= MAX_DIM` (else `invalid("d_out", ..)`);
//! `j`, `j1`, `j2` Hermitian with `D * D` finite entries, `D = d_in d_out` (`check_hermitian`,
//! with their names).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! m = the Hermitian view of j (herm_at); for the distance m_xy = herm_at(j1) - herm_at(j2)
//! (lambda, V) = crate::eigen::eigen_lower(D, m, values, Some(vectors), work)  (ascending)
//! lower = (sum_k |lambda_k|, k ascending) / d_in
//! A_xy = sum_k (v_xk * conj(v_yk)).scale(|lambda_k|)   (k ascending; all x, y)
//! R_ik = sum_a A[(i d_out + a), (k d_out + a)]         (a ascending)
//! upper = max(lambda_max(R), lower), lambda_max = the last value of eigen_lower(d_in, R, ..)
//! ```

use crate::complex::Complex;
use crate::eigen::eigen_lower;
use crate::error::{Error, check_dim, check_hermitian, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, herm_at, prefix_mut, set};
use crate::types::{DiamondBounds, MAX_DIM};

/// Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula
/// exists. The true value is between the two numbers.
///
/// Bounds the diamond norm by `||J||_1 / d_in` and
/// `max(lambda_max(Tr_out |J|), lower)`.
///
/// # Usage
///
/// Use for a Hermiticity-preserving map given by its unnormalized, input-first Choi matrix;
/// use [`diamond_distance_bounds`] to compare two channels. Both bounds are dimensionless.
/// `d_in`, `d_out` are in `1..=MAX_DIM`, with product at most `MAX_DIM`.
/// `j` has exactly `(d_in * d_out)^2` finite Hermitian entries, row-major.
/// Only the lower triangle and real diagonal are used after validation.
/// Do not divide `j` by `d_in`; the lower bound already includes this normalization.
/// The bounds need not meet; use [`crate::pauli_diagonal_diamond`] for that exact case.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d_in` outside `1..=MAX_DIM`, or `d_out` outside that
/// range or with `d_in * d_out > MAX_DIM`; for `j` with the wrong length, a non-finite
/// entry, or failed Hermiticity check. Arguments are checked in signature order.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::diamond_bounds;
/// use ricemath_diamond::Complex;
/// let b = diamond_bounds(1, 1, &[Complex::real(2.0_f64)])?;
/// assert!((b.lower - 2.0).abs() <= f64::EPSILON);
/// assert!((b.upper - 2.0).abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`diamond_distance_bounds`] to compare two channels. Use [`crate::diamond_lower_at`] or
/// [`crate::diamond_lower_product`] to raise the lower limit for an input state that you choose.
/// For Pauli-diagonal maps the two limits meet, and [`crate::pauli_diagonal_diamond`] gives the
/// value directly. See the [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm), and
/// [semidefinite programming](https://en.wikipedia.org/wiki/Semidefinite_programming) for the
/// general exact method that this crate avoids.
///
/// # See also
///
/// - [`diamond_distance_bounds`]: compares two Choi matrices.
/// - [`crate::diamond_lower_at`]: uses a chosen reference state.
///
/// # References
///
/// - Method: `docs/methods/bounds.md#diamond_bounds`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn diamond_bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
) -> Result<DiamondBounds<T>, Error> {
    let d = dimensions(d_in, d_out)?;
    check_hermitian("j", d, j)?;
    let mut m = [Complex::zero(); MAX_DIM * MAX_DIM];
    for x in 0..d {
        for y in 0..d {
            set(&mut m, x * d + y, herm_at(j, d, x, y));
        }
    }
    bounds(d_in, d_out, &mut m)
}

/// Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real
/// channel with a goal channel when no exact formula exists.
///
/// Bounds the diamond distance of two channels using the Hermitian Choi
/// difference `J = J1 - J2`: lower `||J||_1 / d_in`, upper
/// `max(lambda_max(Tr_out |J|), lower)`.
///
/// # Usage
///
/// Use to compare two channels from unnormalized, input-first Choi matrices;
/// use [`diamond_bounds`] if their difference is already available. The distance is dimensionless.
/// `d_in`, `d_out` are in `1..=MAX_DIM`, with product at most `MAX_DIM`.
/// Each matrix has exactly `(d_in * d_out)^2` finite Hermitian entries, row-major.
/// Only their lower triangles and real diagonals are used after validation.
/// Complete positivity and trace preservation are not checked; supply channel matrices
/// for a channel distance. A gap between the bounds is not an exact distance.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d_in` outside `1..=MAX_DIM`, or `d_out` outside that
/// range or with `d_in * d_out > MAX_DIM`; for `j1` or `j2` with the wrong length,
/// a non-finite entry, or failed Hermiticity check. Checks follow signature order.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
/// ```
/// use ricemath_diamond::diamond_distance_bounds;
/// use ricemath_diamond::Complex;
/// let j = [Complex::real(1.0_f64)];
/// let b = diamond_distance_bounds(1, 1, &j, &j)?;
/// assert!(b.lower.abs() <= f64::EPSILON && b.upper.abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// It applies [`diamond_bounds`] to the difference of the two Choi matrices. Build the matrices
/// with [`crate::choi_from_kraus`] or [`crate::choi_of_unitary`]. For two qubit unitaries,
/// [`crate::unitary_diamond_qubit`] gives the exact value. If the gap is too wide,
/// [`crate::diamond_lower_at`] can raise the lower limit. See the [diamond
/// norm](https://en.wikipedia.org/wiki/Diamond_norm).
///
/// # See also
///
/// - [`diamond_bounds`]: bounds one map.
/// - [`crate::unitary_diamond_qubit`]: gives an exact qubit unitary distance.
///
/// # References
///
/// - Method: `docs/methods/bounds.md#diamond_distance_bounds`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn diamond_distance_bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j1: &[Complex<T>],
    j2: &[Complex<T>],
) -> Result<DiamondBounds<T>, Error> {
    let d = dimensions(d_in, d_out)?;
    check_hermitian("j1", d, j1)?;
    check_hermitian("j2", d, j2)?;
    let mut m = [Complex::zero(); MAX_DIM * MAX_DIM];
    for x in 0..d {
        for y in 0..d {
            set(
                &mut m,
                x * d + y,
                herm_at(j1, d, x, y) - herm_at(j2, d, x, y),
            );
        }
    }
    bounds(d_in, d_out, &mut m)
}

fn dimensions(d_in: usize, d_out: usize) -> Result<usize, Error> {
    check_dim("d_in", d_in)?;
    check_dim("d_out", d_out)?;
    let d = d_in * d_out;
    if d > MAX_DIM {
        return Err(invalid("d_out", "d_in * d_out must be at most MAX_DIM"));
    }
    Ok(d)
}

fn bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    m: &mut [Complex<T>],
) -> Result<DiamondBounds<T>, Error> {
    let d = d_in * d_out;
    let mut values = [T::ZERO; MAX_DIM];
    let mut vectors = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(
        d,
        m,
        prefix_mut("values", &mut values, d)?,
        Some(&mut vectors),
        prefix_mut("work", &mut work, d * d)?,
    )?;
    let mut sum = T::ZERO;
    for k in 0..d {
        sum = sum + get_real(&values, k).abs();
    }
    let lower = sum / T::from_usize(d_in);
    // The input is no longer needed: reuse its storage for |J|.
    for x in 0..d {
        for y in 0..d {
            let mut z = Complex::zero();
            for k in 0..d {
                z = z
                    + (get(&vectors, x * d + k) * get(&vectors, y * d + k).conj())
                        .scale(get_real(&values, k).abs());
            }
            set(m, x * d + y, z);
        }
    }
    for i in 0..d_in {
        for k in 0..d_in {
            let mut z = Complex::zero();
            for a in 0..d_out {
                z = z + get(m, (i * d_out + a) * d + k * d_out + a);
            }
            set(&mut work, i * d_in + k, z);
        }
    }
    eigen_lower(
        d_in,
        &work,
        prefix_mut("values", &mut values, d_in)?,
        None,
        prefix_mut("work", m, d_in * d_in)?,
    )?;
    Ok(DiamondBounds {
        lower,
        upper: get_real(&values, d_in - 1).max(lower),
    })
}
