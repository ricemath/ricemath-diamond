//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;
use crate::matrix::get;
use crate::types::MAX_DIM;

/// Why a function gave no value.
///
/// Units, range and layout: no units; an enum of two variants, compared by value, that carries only
/// static text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a dimension of 0 or above [`MAX_DIM`](crate::MAX_DIM), a slice
    /// of the wrong length, a NaN or infinite entry, a matrix that is not Hermitian or not
    /// unitary, a state with a negative eigenvalue or a wrong trace, or a parameter outside its
    /// range.
    ///
    /// Units, range and layout: no units; `name` is the argument name of the signature and `reason`
    /// is static English text.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the method gives no value: the Jacobi iteration did not
    /// converge.
    ///
    /// Units, range and layout: no units; `reason` is static English text, no numeric field.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that a dimension is in `1..=MAX_DIM`.
pub(crate) fn check_dim(name: &'static str, d: usize) -> Result<(), Error> {
    if (1..=MAX_DIM).contains(&d) {
        Ok(())
    } else {
        Err(invalid(name, "must be in 1 ..= MAX_DIM"))
    }
}

/// Checks that a slice has exactly `len` entries and that each entry is finite.
pub(crate) fn check_values<T: Float>(
    name: &'static str,
    values: &[Complex<T>],
    len: usize,
) -> Result<(), Error> {
    if values.len() != len {
        return Err(invalid(name, "has the wrong length"));
    }
    if values.iter().all(|z| z.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each entry must be finite"))
    }
}

/// Checks a `d x d` matrix (row-major, `d * d` finite entries) that must be Hermitian: for
/// `i > j`, `|a_ij - conj(a_ji)|` and `|im a_ii|` (in the largest of the two parts) are at most
/// `64 eps m`, with `m` the largest part of an entry. The functions then read only the lower
/// triangle and the real part of the diagonal (design point C5).
pub(crate) fn check_hermitian<T: Float>(
    name: &'static str,
    d: usize,
    a: &[Complex<T>],
) -> Result<(), Error> {
    check_values(name, a, d * d)?;
    let m = a
        .iter()
        .fold(T::ZERO, |m, z| m.max(z.re.abs()).max(z.im.abs()));
    let tol = T::from_u32(64) * T::EPSILON * m;
    for i in 0..d {
        if get(a, i * d + i).im.abs() > tol {
            return Err(invalid(
                name,
                "must be Hermitian (the diagonal is not real)",
            ));
        }
        for j in 0..i {
            let e = get(a, i * d + j) - get(a, j * d + i).conj();
            if e.re.abs() > tol || e.im.abs() > tol {
                return Err(invalid(name, "must be Hermitian"));
            }
        }
    }
    Ok(())
}

/// The tolerance of the validity checks of physical inputs (unitarity, trace 1, norm 1):
/// `2^-12`. It catches a wrong input, not rounding: an input rounded to `f32` passes in `f64`.
pub(crate) const PHYSICAL_TOL: f64 = 1.0 / 4096.0;

/// Checks a `d x d` matrix (row-major, `d * d` finite entries) that must be unitary: each
/// entry of `U^dagger U - I` has a modulus of at most [`PHYSICAL_TOL`].
pub(crate) fn check_unitary<T: Float>(
    name: &'static str,
    d: usize,
    u: &[Complex<T>],
) -> Result<(), Error> {
    check_values(name, u, d * d)?;
    let tol = T::from_f64(PHYSICAL_TOL);
    for i in 0..d {
        for j in 0..d {
            let mut s = Complex::zero();
            for k in 0..d {
                s = s + get(u, k * d + i).conj() * get(u, k * d + j);
            }
            if i == j {
                s = s - Complex::one();
            }
            let m = s.abs();
            if m.is_nan() || m > tol {
                return Err(invalid(name, "must be unitary"));
            }
        }
    }
    Ok(())
}

/// Checks that an output or work slice has at least `need` entries.
pub(crate) fn check_room(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(invalid(name, "is too short"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_dim, check_hermitian, check_room, check_unitary, check_values, invalid,
    };
    use crate::complex::Complex;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    #[test]
    fn checks() {
        assert_eq!(check_dim("d", 1), Ok(()));
        assert_eq!(check_dim("d", 16), Ok(()));
        assert!(matches!(
            check_dim("d", 0),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(check_dim("d", 17).is_err());
        assert_eq!(check_values("ket", &[c(1.0, 0.0)], 1), Ok(()));
        assert!(check_values("ket", &[c(1.0, 0.0)], 2).is_err());
        assert!(check_values("ket", &[c(f64::NAN, 0.0)], 1).is_err());
        assert_eq!(check_room("out", 4, 4), Ok(()));
        assert!(matches!(
            check_room("out", 3, 4),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
    }

    #[test]
    fn hermitian_check() {
        let h = [c(1.0, 0.0), c(0.5, -0.25), c(0.5, 0.25), c(2.0, 0.0)];
        assert_eq!(check_hermitian("a", 2, &h), Ok(()));
        let mut bad = h;
        bad[1] = c(0.5, 0.25);
        assert!(matches!(
            check_hermitian("a", 2, &bad),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        let mut diag = h;
        diag[3] = c(2.0, 1e-3);
        assert!(check_hermitian("a", 2, &diag).is_err());
        let mut near = h;
        near[1] = c(0.5 + 1e-15, -0.25);
        assert_eq!(check_hermitian("a", 2, &near), Ok(()));
        assert!(check_hermitian("a", 2, &h[..3]).is_err());
    }

    #[test]
    fn unitary_check() {
        let h = 0.5_f64;
        let u = [c(h, h), c(h, -h), c(h, h), c(-h, h)];
        assert_eq!(check_unitary("u", 2, &u), Ok(()));
        let mut bad = u;
        bad[0] = c(0.6, 0.5);
        assert!(matches!(
            check_unitary("u", 2, &bad),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        assert!(check_unitary("u", 2, &u[..3]).is_err());
        let mut nan = u;
        nan[3] = c(f64::NAN, 0.0);
        assert!(check_unitary("u", 2, &nan).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "j",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input j: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
