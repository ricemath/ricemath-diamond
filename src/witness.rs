//! Lower bounds of the diamond norm from a stated input: a reference state `sigma` (an
//! entangled input) or a pure product input `|phi>`.
//!
//! Status: implemented. Row `INPUT-STATE-LOWER-BOUNDS` writes this module and its test file
//! `tests/witness.rs`, and sets `status: implemented` in `spec/witness.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn diamond_lower_at<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>], sigma: &[Complex<T>]) -> Result<T, Error>
//! pub fn diamond_lower_product<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>], ket: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Bounds"): every pure input of the input and a reference system is
//! `(sqrt(sigma) x I) |Omega>` up to a unitary on the reference, so
//! `||(sqrt(sigma) x I) J (sqrt(sigma) x I)||_1 <= ||Phi||_diamond` for every state `sigma`, with
//! equality for the best one; `sigma = I / d_in` gives the lower bound of `diamond_bounds`. A
//! product input `|phi>` gives `||Phi(|phi><phi|)||_1` with
//! `Phi(|phi><phi|)_ab = sum_ij phi_i conj(phi_j) J[(i d_out + a), (j d_out + b)]`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d_in` in `1..=MAX_DIM` (`check_dim`, `"d_in"`); `d_out` in `1..=MAX_DIM`
//! (`check_dim`, `"d_out"`); `d_in * d_out <= MAX_DIM` (else `invalid("d_out", ..)`);
//! `j` Hermitian with `D * D` finite entries, `D = d_in d_out` (`check_hermitian`, `"j"`);
//! `sigma` Hermitian `d_in x d_in` (`check_hermitian`, `"sigma"`), with
//! `|sum_i re sigma_ii - 1| <= crate::error::PHYSICAL_TOL` (else `invalid("sigma", ..)`) and no
//! eigenvalue below `-c` (`c = crate::eigen::cutoff`; else `invalid("sigma", ..)`); `ket`
//! exactly `d_in` finite entries with `|sum_i |phi_i|^2 - 1| <= PHYSICAL_TOL` (else
//! `invalid("ket", ..)`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! diamond_lower_at:
//!   (lambda, V) = eigen_lower(d_in, sigma, ..); mu_k = sqrt(lambda_k) for lambda_k > c, else 0
//!   S_ij = sum_k (v_ik * conj(v_jk)).scale(mu_k)        (k ascending)
//!   T_(i a), y = sum_k S_ik * herm_at(j, D, k d_out + a, y)       (k ascending; all y)
//!   M_x, (k b) = sum_l T_x, (l d_out + b) * S_lk                  (l ascending)
//!   result = sum_k |lambda_k(M)| over eigen_lower(D, M, ..) (it reads the lower triangle of M)
//! diamond_lower_product:
//!   X_ab = sum_i sum_k (phi_i * conj(phi_k)) * herm_at(j, D, i d_out + a, k d_out + b)
//!          (i outer, k inner, both ascending)
//!   result = sum_k |lambda_k(X)| over eigen_lower(d_out, X, ..)
//! ```

use crate::eigen::{cutoff, eigen_lower};
use crate::error::{PHYSICAL_TOL, check_dim, check_hermitian, check_values, invalid};
use crate::matrix::{get, get_real, herm_at, prefix_mut, set};
use crate::{Complex, Error, Float, MAX_DIM};

/// Gives a lower limit for the diamond norm of a difference of channels, for one input state that
/// you choose. Use it when you know a good input state and want a quick, sure lower number.
///
/// Returns `||(sqrt(sigma) x I) J (sqrt(sigma) x I)||_1`, a diamond-norm lower bound.
///
/// # Usage
///
/// Use to test a reference state with an entangled input; use [`diamond_lower_product`]
/// for a ket without a reference. Dimensions are in `1..=MAX_DIM`, with product at most
/// `MAX_DIM`. `j` is row-major, input-first Hermitian Choi data, with exactly
/// `(d_in * d_out)^2` finite entries. `sigma` has `d_in^2` finite Hermitian entries and
/// trace 1 within `2^-12`; eigenvalues in `[-c, c]` count as zero, where
/// `c = 8 d_in eps max |lambda|` and `eps` is the epsilon of `T`. Pure states are valid.
/// The result is dimensionless for channel differences. Supply a trace-1 reference state,
/// not a ket; this evaluates one witness rather than optimizing over states.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `d_in` or `d_out` outside `1..=MAX_DIM`, or `d_out`
/// when the dimension product exceeds [`MAX_DIM`]; `j` for a wrong length, nonfinite
/// entry or failure of the Hermitian check; `sigma` for a wrong length, nonfinite entry,
/// failure of the Hermitian check, trace differing from 1 by more than `2^-12`, or an
/// eigenvalue below `-c`. Checks run in that order. [`Error::NoValue`] means an eigen
/// decomposition did not converge.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{diamond_lower_at, choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let mut j = [zero; 16];
/// let mut j_x = [zero; 16];
/// choi_of_unitary(2, &[one, zero, zero, one], &mut j).unwrap();
/// choi_of_unitary(2, &[zero, one, one, zero], &mut j_x).unwrap();
/// for (entry, x) in j.iter_mut().zip(j_x) { *entry = *entry - x; }
/// // The maximally mixed reference witnesses identity versus a bit flip.
/// let half = Complex::real(0.5);
/// let sigma = [half, zero, zero, half];
/// let lower = diamond_lower_at(2, 2, &j, &sigma).unwrap();
/// assert!((lower - 2.0).abs() <= 32.0 * f64::EPSILON * 2.0);
/// ```
///
/// # How it fits
///
/// With `sigma = I / d_in` it gives the lower limit of [`crate::diamond_bounds`]. For a pure input
/// without a reference system, use [`diamond_lower_product`]. [`crate::psd_sqrt`] uses the same
/// eigenvalue cutoff. See the [diamond norm](https://en.wikipedia.org/wiki/Diamond_norm).
///
/// # See also
///
/// - [`diamond_lower_product`]: a witness from a pure input without a reference.
/// - [`crate::diamond_bounds`]: two-sided bounds; `sigma = I / d_in` gives its lower value.
/// - [`crate::psd_sqrt`]: the same eigenvalue cutoff for a positive semidefinite square root.
///
/// # References
///
/// - Method: `docs/methods/witness.md#diamond_lower_at`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn diamond_lower_at<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    sigma: &[Complex<T>],
) -> Result<T, Error> {
    let d = check_choi(d_in, d_out, j)?;
    check_hermitian("sigma", d_in, sigma)?;
    let trace = (0..d_in).fold(T::ZERO, |s, i| s + get(sigma, i * d_in + i).re);
    if (trace - T::ONE).abs() > T::from_f64(PHYSICAL_TOL) {
        return Err(invalid("sigma", "must have trace 1"));
    }
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut vectors = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut buf = [T::ZERO; MAX_DIM];
    let values = prefix_mut("sigma", &mut buf, d_in)?;
    eigen_lower(d_in, sigma, values, Some(&mut vectors), &mut work)?;
    let c = cutoff(d_in, values.iter().fold(T::ZERO, |m, v| m.max(v.abs())));
    for v in values.iter_mut() {
        if *v < -c {
            return Err(invalid("sigma", "has a negative eigenvalue"));
        }
        *v = if *v > c { v.sqrt() } else { T::ZERO };
    }
    let mut root = [Complex::zero(); MAX_DIM * MAX_DIM];
    for i in 0..d_in {
        for k in 0..d_in {
            let mut s = Complex::zero();
            for l in 0..d_in {
                let z = get(&vectors, i * d_in + l) * get(&vectors, k * d_in + l).conj();
                s = s + z.scale(get_real(values, l));
            }
            set(&mut root, i * d_in + k, s);
        }
    }
    let mut temp = [Complex::zero(); MAX_DIM * MAX_DIM];
    for i in 0..d_in {
        for a in 0..d_out {
            for y in 0..d {
                let mut s = Complex::zero();
                for k in 0..d_in {
                    s = s + get(&root, i * d_in + k) * herm_at(j, d, k * d_out + a, y);
                }
                set(&mut temp, (i * d_out + a) * d + y, s);
            }
        }
    }
    for x in 0..d {
        for k in 0..d_in {
            for b in 0..d_out {
                let mut s = Complex::zero();
                for l in 0..d_in {
                    s = s + get(&temp, x * d + l * d_out + b) * get(&root, l * d_in + k);
                }
                set(&mut vectors, x * d + k * d_out + b, s);
            }
        }
    }
    trace_norm(d, &vectors)
}

/// Gives a lower limit for the diamond norm of a difference of channels, for one pure input state
/// that you choose. Use it when you can write your input as a single list of amplitudes.
///
/// Returns `||Phi(|phi><phi|)||_1`, a diamond-norm lower bound for product input `ket`.
///
/// # Usage
///
/// Use for a pure input without a reference system; use [`diamond_lower_at`] for an
/// entangled input specified by a reference state. Dimensions are in `1..=MAX_DIM` with
/// product at most `MAX_DIM`; `j` has exactly `(d_in * d_out)^2` finite Hermitian entries,
/// row-major with input first. `ket` has exactly `d_in` finite amplitudes and squared
/// norm 1 within `2^-12`. Supply amplitudes, not probabilities or a density matrix.
/// The output matrix has entries `sum_i sum_k phi_i conj(phi_k) J[(i,a),(k,b)]`.
/// The result is dimensionless for channel differences and evaluates only this input;
/// it need not attain the diamond norm.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `d_in` or `d_out` outside `1..=MAX_DIM`, or `d_out`
/// when the dimension product exceeds [`MAX_DIM`]; `j` for a wrong length, nonfinite
/// entry or failure of the Hermitian check; `ket` for a length other than `d_in`, a
/// nonfinite amplitude or squared norm differing from 1 by more than `2^-12`.
/// Checks run in that order. [`Error::NoValue`] means the output eigen decomposition
/// did not converge.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{diamond_lower_product, choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let mut j = [zero; 16];
/// let mut j_x = [zero; 16];
/// choi_of_unitary(2, &[one, zero, zero, one], &mut j).unwrap();
/// choi_of_unitary(2, &[zero, one, one, zero], &mut j_x).unwrap();
/// for (entry, x) in j.iter_mut().zip(j_x) { *entry = *entry - x; }
/// // Input |0> distinguishes identity from a bit flip without a reference.
/// let lower = diamond_lower_product(2, 2, &j, &[one, zero]).unwrap();
/// assert!((lower - 2.0).abs() <= 32.0 * f64::EPSILON * 2.0);
/// ```
///
/// # How it fits
///
/// Use [`diamond_lower_at`] when the input may be entangled with a reference system. Use
/// [`crate::diamond_bounds`] when you do not want to pick an input. See the [diamond
/// norm](https://en.wikipedia.org/wiki/Diamond_norm).
///
/// # See also
///
/// - [`diamond_lower_at`]: allow a reference system, including entangled inputs.
/// - [`crate::diamond_bounds`]: bounds without selecting an input state.
/// - [`crate::diamond_distance_bounds`]: bounds from two separate channel Choi matrices.
///
/// # References
///
/// - Method: `docs/methods/witness.md#diamond_lower_product`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn diamond_lower_product<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    ket: &[Complex<T>],
) -> Result<T, Error> {
    let d = check_choi(d_in, d_out, j)?;
    check_values("ket", ket, d_in)?;
    let norm = ket.iter().fold(T::ZERO, |s, z| s + z.norm_sqr());
    if (norm - T::ONE).abs() > T::from_f64(PHYSICAL_TOL) {
        return Err(invalid("ket", "must have norm 1"));
    }
    let mut output = [Complex::zero(); MAX_DIM * MAX_DIM];
    for a in 0..d_out {
        for b in 0..d_out {
            let mut s = Complex::zero();
            for i in 0..d_in {
                for k in 0..d_in {
                    s = s
                        + (get(ket, i) * get(ket, k).conj())
                            * herm_at(j, d, i * d_out + a, k * d_out + b);
                }
            }
            set(&mut output, a * d_out + b, s);
        }
    }
    trace_norm(d_out, &output)
}

fn check_choi<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>]) -> Result<usize, Error> {
    check_dim("d_in", d_in)?;
    check_dim("d_out", d_out)?;
    let d = d_in * d_out;
    if d > MAX_DIM {
        return Err(invalid("d_out", "dimension product exceeds MAX_DIM"));
    }
    check_hermitian("j", d, j)?;
    Ok(d)
}

fn trace_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error> {
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut buf = [T::ZERO; MAX_DIM];
    let values = prefix_mut("d", &mut buf, d)?;
    eigen_lower(d, a, values, None, &mut work)?;
    Ok(values.iter().fold(T::ZERO, |s, v| s + v.abs()))
}
