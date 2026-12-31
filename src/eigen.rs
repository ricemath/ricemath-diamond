//! Eigenvalues and eigenvectors of Hermitian matrices (the cyclic complex Jacobi method), and
//! the square root of a positive semidefinite matrix.
//!
//! Status: implemented in the seed (spec `spec/eigen.yaml`). The function rows use the
//! crate-internal entry `eigen_lower` (no Hermitian check, for a matrix that a row computed)
//! and `cutoff` (design point C7 of `PLAN.md`).
//!
//! Method (`tools/oracle/mirror.py` follows it):
//!
//! 1. `m` = the largest `|re|` or `|im|` of the lower triangle and the diagonal. For `m = 0`
//!    every eigenvalue is 0 and the vectors are the identity.
//! 2. `e = m.exponent()`; the work copy is the Hermitian matrix of the lower triangle times
//!    `2^-e` (exact; no overflow or underflow of squares).
//! 3. Sweeps over `p < q` in row order until `sum_{i != j} |w_ij|^2 <= eps^2 sum_ij |w_ij|^2`
//!    (at most 64 sweeps, else [`Error::NoValue`]). The rotation of the plane `(p, q)` with
//!    `g = |w_pq|` (skipped when `g = 0`): `tau = (w_qq - w_pp) / (2 g)`,
//!    `t = sign(tau) / (|tau| + sqrt(1 + tau^2))` (`t = 1` for `tau = 0`), `c = 1 / sqrt(1 +
//!    t^2)`, `s = t c`, `h = conj(w_pq) / g`; `w_pp -= t g`, `w_qq += t g`, `w_pq = w_qp = 0`;
//!    for each other row `r`: `x = w_rp`, `y = h w_rq`, `w_rp = c x - s y`, `w_rq = s x + c y`
//!    and the conjugates in row `p` and `q`; the vectors get the same column update.
//! 4. The eigenvalues are the diagonal times `2^e`, sorted ascending (a stable insertion
//!    sort; the vector columns move with them).

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, get_real, herm_at, prefix_mut, set, set_real};
use crate::types::MAX_DIM;

/// The largest number of Jacobi sweeps.
const MAX_SWEEPS: usize = 64;

/// Finds the eigenvalues of a Hermitian matrix and sorts them from the smallest to the largest. Use
/// it when you need only these numbers.
///
/// The eigenvalues of the Hermitian `d x d` matrix `a`, ascending, in `values[..d]`.
///
/// # Usage
///
/// Use when only the spectrum is needed; use [`hermitian_eigen`] for eigenvectors too.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries.
/// `values` needs at least `d` entries; eigenvalues are ascending and have the units of `a`.
/// The unused output tail is unchanged. After validation, only the lower triangle and
/// real diagonal are used. A general non-Hermitian matrix is not accepted.
/// Negative eigenvalues are retained; use [`psd_sqrt`] for a positive semidefinite root.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"a"` for a length other than
/// `d * d`, a NaN or infinite entry, or a matrix that is not Hermitian; `"values"` for a slice
/// that is too short. [`Error::NoValue`] when the iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::Complex;
/// use ricemath_diamond::hermitian_eigenvalues;
/// let a = [
///     Complex::new(2.0_f64, 0.0), Complex::new(0.0, -1.0),
///     Complex::new(0.0, 1.0), Complex::new(2.0, 0.0),
/// ];
/// let mut values = [0.0; 2];
/// hermitian_eigenvalues(2, &a, &mut values).unwrap();
/// assert!((values[0] - 1.0).abs() < 1e-15 && (values[1] - 3.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Call [`hermitian_eigen`] when you also need the eigenvectors, and [`psd_sqrt`] for a matrix
/// square root. [`crate::trace_norm`] and [`crate::operator_norm`] run the same solver and return
/// one number. The method is the cyclic complex [Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm).
///
/// # See also
///
/// - [`hermitian_eigen`]: also returns eigenvectors.
/// - [`psd_sqrt`]: computes a positive semidefinite root.
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `a` is `d * d` row-major entries;
/// `values[..d]` are real, ascending, in the units of `a`.
///
/// # References
///
/// - Method: `docs/methods/eigen.md#hermitian_eigenvalues`.
/// - Golub et al. (n.d.) Matrix Computations; role: algorithm; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn hermitian_eigenvalues<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("values", values.len(), d)?;
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, values, None, &mut work)
}

/// Finds the eigenvalues of a Hermitian matrix and the direction (eigenvector) that goes with each
/// one. Use it when you need the directions, for example to build a new matrix.
///
/// The eigenvalues (ascending, in `values[..d]`) and the eigenvectors (column `k` of the
/// row-major `d x d` matrix `vectors` belongs to `values[k]`) of the Hermitian matrix `a`.
///
/// # Usage
///
/// Use for eigenvectors and eigenvalues; use [`hermitian_eigenvalues`] for the spectrum alone.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries.
/// `values` needs `d` entries and `vectors` needs `d * d`; unused tails are unchanged.
/// Eigenvalues are ascending, with the units of `a`; eigenvectors are dimensionless.
/// Column `k` of row-major `vectors` belongs to `values[k]`, not row `k`.
/// Only the lower triangle and real diagonal of `a` are used after validation.
/// Vectors are orthonormal, but their phases and bases within degenerate eigenspaces
/// are not unique; compare residuals rather than individual vector entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; `a` with a length other
/// than `d * d`, a non-finite entry, or failed Hermiticity check; `values` shorter than
/// `d`; or `vectors` shorter than `d * d`. Checks follow signature order.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::Complex;
/// use ricemath_diamond::hermitian_eigen;
/// let a = [
///     Complex::new(1.0_f64, 0.0), Complex::new(1.0, 0.0),
///     Complex::new(1.0, 0.0), Complex::new(1.0, 0.0),
/// ];
/// let (mut values, mut vectors) = ([0.0; 2], [Complex::zero(); 4]);
/// hermitian_eigen(2, &a, &mut values, &mut vectors).unwrap();
/// // The eigenvector of the eigenvalue 2 is (1, 1) / sqrt(2), up to a phase.
/// assert!((values[1] - 2.0).abs() < 1e-15);
/// assert!((vectors[1].abs() - vectors[3].abs()).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Call [`hermitian_eigenvalues`] when you do not need the vectors. [`psd_sqrt`] uses the
/// eigenvalues and vectors to build a matrix root. The method is the cyclic complex [Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm); see also
/// [eigendecomposition](https://en.wikipedia.org/wiki/Eigendecomposition_of_a_matrix).
///
/// # See also
///
/// - [`hermitian_eigenvalues`]: returns only eigenvalues.
/// - [`psd_sqrt`]: reconstructs a matrix square root.
///
/// # References
///
/// - Method: `docs/methods/eigen.md#hermitian_eigen`.
/// - Golub et al. (n.d.) Matrix Computations; role: algorithm; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn hermitian_eigen<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    vectors: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("values", values.len(), d)?;
    check_room("vectors", vectors.len(), d * d)?;
    let mut work = [Complex::zero(); MAX_DIM * MAX_DIM];
    eigen_lower(d, a, values, Some(vectors), &mut work)
}

/// Finds the square root of a matrix that has no negative eigenvalue. The result `R` is a matrix
/// with `R R = a`. Use it when a formula asks for the root of a state or of an operator.
///
/// The square root `R` of the positive semidefinite matrix `a`: the Hermitian matrix with
/// `R R = a` and no negative eigenvalue, in `out[..d * d]` (row-major).
///
/// # Usage
///
/// Use for a positive semidefinite matrix root; use [`hermitian_eigen`] for its full spectrum.
/// `d` is in `1..=MAX_DIM`; `a` has exactly `d * d` finite, row-major Hermitian entries.
/// `out` needs at least `d * d` entries; its unused tail is unchanged.
/// Only the lower triangle and real diagonal of `a` are used after validation.
/// Eigenvalues with modulus at most `c = 8 d eps max |lambda|` count as zero.
/// Use `f64` when small positive eigenvalues must survive the larger `f32` cutoff.
/// This is a matrix square root, not an entrywise root; output units are the square root
/// of the input units. A singular positive semidefinite input is accepted.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`; `a` with a length other
/// than `d * d`, a non-finite entry, or failed Hermiticity check; or `out` shorter
/// than `d * d`. After those checks, an eigenvalue below `-c` also rejects `a`.
/// [`Error::NoValue`] if the Jacobi iteration does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::Complex;
/// use ricemath_diamond::psd_sqrt;
/// let a = [
///     Complex::new(4.0_f64, 0.0), Complex::zero(),
///     Complex::zero(), Complex::new(9.0, 0.0),
/// ];
/// let mut out = [Complex::zero(); 4];
/// psd_sqrt(2, &a, &mut out).unwrap();
/// assert!((out[0].re - 2.0).abs() < 1e-15 && (out[3].re - 3.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// [`hermitian_eigen`] gives the full spectrum of the same matrix. [`crate::diamond_lower_at`] uses
/// the same eigenvalue cutoff for the root of its reference state. See [square root of a
/// matrix](https://en.wikipedia.org/wiki/Square_root_of_a_matrix) and [positive semidefinite
/// matrix](https://en.wikipedia.org/wiki/Definite_matrix).
///
/// # See also
///
/// - [`hermitian_eigen`]: returns the full eigendecomposition.
/// - [`hermitian_eigenvalues`]: returns only eigenvalues.
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `a` and `out[..d * d]` are row-major;
/// `out` has the square root of the units of `a`.
///
/// # References
///
/// - Method: `docs/methods/eigen.md#psd_sqrt`.
/// - Golub et al. (n.d.) Matrix Computations; role: see-also; locator: missing; not read.
pub fn psd_sqrt<T: Float>(d: usize, a: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error> {
    check_dim("d", d)?;
    check_hermitian("a", d, a)?;
    check_room("out", out.len(), d * d)?;
    let mut copy = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut vectors = [Complex::zero(); MAX_DIM * MAX_DIM];
    let mut buf = [T::ZERO; MAX_DIM];
    let values = prefix_mut("d", &mut buf, d)?;
    eigen_lower(d, a, values, Some(&mut vectors), &mut copy)?;
    let top = values.iter().fold(T::ZERO, |m, v| m.max(v.abs()));
    let c = cutoff(d, top);
    for v in values.iter_mut() {
        if *v < -c {
            return Err(invalid("a", "has a negative eigenvalue"));
        }
        *v = if *v > c { v.sqrt() } else { T::ZERO };
    }
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                let t = get(&vectors, i * d + k) * get(&vectors, j * d + k).conj();
                s = s + t.scale(get_real(values, k));
            }
            set(out, i * d + j, s);
        }
    }
    Ok(())
}

/// The cutoff `8 d eps top` (design point C7): an eigenvalue of a positive semidefinite
/// matrix of dimension `d` with modulus at most this (`top` = the largest modulus) counts as
/// 0; one below its negative is an error.
pub(crate) fn cutoff<T: Float>(d: usize, top: T) -> T {
    T::from_usize(8 * d) * T::EPSILON * top
}

/// The eigen decomposition of the Hermitian matrix of the lower triangle of `a` (no input
/// check: the caller checked the lengths, `values` has `d` entries, `vectors` and `work`
/// `d * d`). The module doc states the method.
pub(crate) fn eigen_lower<T: Float>(
    d: usize,
    a: &[Complex<T>],
    values: &mut [T],
    mut vectors: Option<&mut [Complex<T>]>,
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let mut m = T::ZERO;
    for i in 0..d {
        for j in 0..=i {
            let z = get(a, i * d + j);
            m = m.max(z.re.abs()).max(z.im.abs());
        }
    }
    if let Some(v) = vectors.as_deref_mut() {
        for i in 0..d {
            for j in 0..d {
                let one = if i == j {
                    Complex::one()
                } else {
                    Complex::zero()
                };
                set(v, i * d + j, one);
            }
        }
    }
    // m is finite: the entries are checked first.
    if m <= T::ZERO {
        for i in 0..d {
            set_real(values, i, T::ZERO);
        }
        return Ok(());
    }
    let e = m.exponent();
    for i in 0..d {
        for j in 0..d {
            let z = herm_at(a, d, i, j);
            set(
                work,
                i * d + j,
                Complex::new(z.re.scale_pow2(-e), z.im.scale_pow2(-e)),
            );
        }
    }
    iterate(d, work, vectors.as_deref_mut())?;
    for i in 0..d {
        let value = get(work, i * d + i).re.scale_pow2(e);
        if !value.is_finite() {
            return Err(Error::NoValue {
                reason: "an eigenvalue is too large for the float type",
            });
        }
        set_real(values, i, value);
    }
    sort(d, values, vectors);
    Ok(())
}

/// The Jacobi sweeps until the off-diagonal part is negligible (step 3 of the module doc).
fn iterate<T: Float>(
    d: usize,
    w: &mut [Complex<T>],
    mut vectors: Option<&mut [Complex<T>]>,
) -> Result<(), Error> {
    let fro2 = w.iter().fold(T::ZERO, |s, z| s + z.norm_sqr());
    let tol = T::EPSILON * T::EPSILON * fro2;
    let mut sweep = 0;
    loop {
        let mut off2 = T::ZERO;
        for i in 0..d {
            for j in 0..d {
                if i != j {
                    off2 = off2 + get(w, i * d + j).norm_sqr();
                }
            }
        }
        if off2 <= tol {
            return Ok(());
        }
        if sweep == MAX_SWEEPS {
            return Err(Error::NoValue {
                reason: "the Jacobi iteration did not converge",
            });
        }
        for p in 0..d {
            for q in p + 1..d {
                rotate(d, w, vectors.as_deref_mut(), p, q);
            }
        }
        sweep += 1;
    }
}

/// One Jacobi rotation in the plane `(p, q)` (step 3 of the module doc).
fn rotate<T: Float>(
    d: usize,
    w: &mut [Complex<T>],
    vectors: Option<&mut [Complex<T>]>,
    p: usize,
    q: usize,
) {
    let apq = get(w, p * d + q);
    let g = apq.abs();
    if g <= T::ZERO {
        return;
    }
    let (app, aqq) = (get(w, p * d + p).re, get(w, q * d + q).re);
    let tau = (aqq - app) / (g + g);
    let mut t = T::ONE / (tau.abs() + (T::ONE + tau * tau).sqrt());
    if tau < T::ZERO {
        t = -t;
    }
    let c = T::ONE / (T::ONE + t * t).sqrt();
    let s = t * c;
    let h = Complex::new(apq.re / g, -(apq.im / g));
    let tg = t * g;
    for r in 0..d {
        if r == p || r == q {
            continue;
        }
        let x = get(w, r * d + p);
        let y = h * get(w, r * d + q);
        let xn = x.scale(c) - y.scale(s);
        let yn = x.scale(s) + y.scale(c);
        set(w, r * d + p, xn);
        set(w, r * d + q, yn);
        set(w, p * d + r, xn.conj());
        set(w, q * d + r, yn.conj());
    }
    set(w, p * d + p, Complex::real(app - tg));
    set(w, q * d + q, Complex::real(aqq + tg));
    set(w, p * d + q, Complex::zero());
    set(w, q * d + p, Complex::zero());
    if let Some(v) = vectors {
        for r in 0..d {
            let x = get(v, r * d + p);
            let y = h * get(v, r * d + q);
            set(v, r * d + p, x.scale(c) - y.scale(s));
            set(v, r * d + q, x.scale(s) + y.scale(c));
        }
    }
}

/// Sorts the values ascending (stable insertion sort) and moves the vector columns with them.
fn sort<T: Float>(d: usize, values: &mut [T], mut vectors: Option<&mut [Complex<T>]>) {
    for i in 1..d {
        let mut j = i;
        while j > 0 && get_real(values, j - 1) > get_real(values, j) {
            values.swap(j - 1, j);
            if let Some(v) = vectors.as_deref_mut() {
                for r in 0..d {
                    let x = get(v, r * d + j - 1);
                    set(v, r * d + j - 1, get(v, r * d + j));
                    set(v, r * d + j, x);
                }
            }
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cutoff, eigen_lower, hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    #[test]
    fn iteration_limit_rejects_nonconvergence() {
        // A nonfinite internal work entry prevents the convergence comparison from succeeding.
        // Use a timed worker so a broken counter fails within one second, including under
        // a cross-target runner: launching current_exe would bypass that runner.
        #[cfg(not(feature = "std"))]
        extern crate std;
        use core::time::Duration;
        use std::sync::mpsc;
        let (sender, receiver) = mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            let mut work = [Complex::real(f64::NAN)];
            sender.send(super::iterate(1, &mut work, None)).unwrap();
        });
        assert!(matches!(
            receiver.recv_timeout(Duration::from_secs(1)),
            Ok(Err(Error::NoValue { .. }))
        ));
        worker.join().unwrap();
    }

    #[test]
    fn two_by_two() {
        let a = [c(2.0, 0.0), c(0.0, -1.0), c(0.0, 1.0), c(2.0, 0.0)];
        let (mut vals, mut vecs) = ([0.0; 2], [c(0.0, 0.0); 4]);
        hermitian_eigen(2, &a, &mut vals, &mut vecs).unwrap();
        assert!(Float::abs(vals[0] - 1.0) < 1e-15 && Float::abs(vals[1] - 3.0) < 1e-15);
        // A v = lambda v for each column.
        for k in 0..2 {
            for i in 0..2 {
                let av = a[i * 2] * vecs[k] + a[i * 2 + 1] * vecs[2 + k];
                let lv = vecs[i * 2 + k].scale(vals[k]);
                assert!((av - lv).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn zero_diagonal_and_one_by_one() {
        let mut vals = [9.0_f32; 3];
        hermitian_eigenvalues(3, &[Complex::zero(); 9], &mut vals).unwrap();
        assert!(vals.iter().all(|v| Float::abs(*v) <= 0.0));
        let diag = [c(3.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-1.0, 0.0)];
        let mut v2 = [0.0; 2];
        hermitian_eigenvalues(2, &diag, &mut v2).unwrap();
        assert!(v2[0].to_bits() == (-1.0_f64).to_bits() && v2[1].to_bits() == 3.0_f64.to_bits());
        let mut v1 = [0.0; 1];
        hermitian_eigenvalues(1, &[c(-2.5, 0.0)], &mut v1).unwrap();
        assert_eq!(v1[0].to_bits(), (-2.5_f64).to_bits());
    }

    #[test]
    fn sqrt_and_cutoff() {
        let a = [c(0.5, 0.0), c(0.5, 0.0), c(0.5, 0.0), c(0.5, 0.0)];
        let mut out = [c(0.0, 0.0); 4];
        psd_sqrt(2, &a, &mut out).unwrap();
        for (o, x) in out.iter().zip(a.iter()) {
            assert!((*o - *x).abs() < 1e-15);
        }
        assert!(cutoff(2, 1.0_f64) > 0.0 && cutoff(2, 0.0_f64) <= 0.0);
        let neg = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(-0.0625, 0.0)];
        assert!(matches!(
            psd_sqrt(2, &neg, &mut out),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }

    #[test]
    fn input_checks() {
        let a = [c(1.0, 0.0); 4];
        let mut vals = [0.0; 2];
        assert!(matches!(
            hermitian_eigenvalues(0, &a, &mut vals),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            hermitian_eigenvalues(17, &a, &mut vals),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            hermitian_eigenvalues(2, &a, &mut vals[..1]),
            Err(Error::InvalidInput { name: "values", .. })
        ));
        let mut vecs = [c(0.0, 0.0); 3];
        assert!(matches!(
            hermitian_eigen(2, &a, &mut vals, &mut vecs),
            Err(Error::InvalidInput {
                name: "vectors",
                ..
            })
        ));
        let mut out = [c(0.0, 0.0); 4];
        assert!(matches!(
            psd_sqrt(2, &a, &mut out[..3]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        // The crate-internal entry reads the lower triangle only.
        let lower_only = [c(1.0, 0.0), c(7.0, 7.0), c(0.0, 0.0), c(2.0, 0.0)];
        let mut work = [c(0.0, 0.0); 4];
        eigen_lower(2, &lower_only, &mut vals, None, &mut work).unwrap();
        assert!(vals[0].to_bits() == 1.0_f64.to_bits() && vals[1].to_bits() == 2.0_f64.to_bits());
    }
}
