//! Forms with a standard deviation for the functions that take plain real numbers.
//!
//! Each `NAME_u` takes [`Measured`] inputs and gives an [`Uncertain`] result. The first-order rule
//! `s^2 = sum (df/dx_i s_i)^2` holds for independent inputs. The value is the result of the plain
//! function, bit for bit. The slopes come from central differences (`numeric_slope`), and a slope
//! that is not a single finite number gives an error and never a wrong number.

use core::fmt;

use num_core::measured::{Measured, Uncertain, UncertainError};

use crate::error::Error;
use crate::{discrim, pauli};

/// Why a form with a standard deviation gave no value.
///
/// Units, range and layout: no units; an enum of two variants that carries only static text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainFailure {
    /// The plain function rejects the values of the inputs.
    Input(Error),
    /// The standard deviation is not available.
    Propagation(UncertainError),
}

impl fmt::Display for UncertainFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(e) => write!(f, "{e}"),
            Self::Propagation(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainFailure {}

/// Runs the plain function on the values and the slopes on its closure.
fn propagate<const N: usize>(
    plain: impl Fn(&[f64; N]) -> Result<f64, Error>,
    names: &[&'static str; N],
    inputs: &[Measured<f64>; N],
) -> Result<Uncertain<f64>, UncertainFailure> {
    let x = inputs.map(|m| m.value());
    let u = inputs.map(|m| m.std_dev());
    let value = plain(&x).map_err(UncertainFailure::Input)?;
    let (s, warning) =
        crate::numeric_slope::std_devs(|v| plain(v).ok().map(|r| [r]), names, &x, &u)
            .map_err(UncertainFailure::Propagation)?;
    Ok(Uncertain {
        value,
        std_dev: s[0],
        warning,
    })
}

/// Gives the best chance to tell two depolarizing channels apart, with a standard deviation.
///
/// # Usage
///
/// `prior`, `p` and `q` are measured; `d` is exact. The value equals
/// [`discrim::depolarizing_discrimination`].
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::depolarizing_discrimination_u;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = depolarizing_discrimination_u(m(0.5), 2, m(0.2), m(0.6)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`discrim::depolarizing_discrimination`]
///
/// # Errors
///
/// [`UncertainFailure::Input`] when the plain function rejects the values;
/// [`UncertainFailure::Propagation`] when a slope is not a single finite number.
///
/// # References
///
/// - Method: `docs/methods/discrim.md#depolarizing_discrimination`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn depolarizing_discrimination_u(
    prior: Measured<f64>,
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 3]| discrim::depolarizing_discrimination(x[0], d, x[1], x[2]),
        &["prior", "p", "q"],
        &[prior, p, q],
    )
}

/// Tells you how far apart two depolarizing channels are, with a standard deviation.
///
/// # Usage
///
/// `p` and `q` are measured; `d` is exact. The value equals [`pauli::depolarizing_diamond`].
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::depolarizing_diamond_u;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = depolarizing_diamond_u(2, m(0.2), m(0.6)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::depolarizing_diamond`]
///
/// # Errors
///
/// [`UncertainFailure::Input`] when the plain function rejects the values;
/// [`UncertainFailure::Propagation`] when a slope is not a single finite number (for example at `p = q`).
///
/// # References
///
/// - Method: `docs/methods/pauli.md#depolarizing_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn depolarizing_diamond_u(
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 2]| pauli::depolarizing_diamond(d, x[0], x[1]),
        &["p", "q"],
        &[p, q],
    )
}

/// Tells you how far apart two dephasing channels are, with a standard deviation.
///
/// # Usage
///
/// `p` and `q` are measured; `d` is exact. The value equals [`pauli::dephasing_diamond`].
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::dephasing_diamond_u;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = dephasing_diamond_u(2, m(0.2), m(0.6)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::dephasing_diamond`]
///
/// # Errors
///
/// [`UncertainFailure::Input`] when the plain function rejects the values;
/// [`UncertainFailure::Propagation`] when a slope is not a single finite number (for example at `p = q`).
///
/// # References
///
/// - Method: `docs/methods/pauli.md#dephasing_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn dephasing_diamond_u(
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 2]| pauli::dephasing_diamond(d, x[0], x[1]),
        &["p", "q"],
        &[p, q],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(v: f64, s: f64) -> Measured<f64> {
        Measured::new(v, s).unwrap()
    }

    #[test]
    fn diamond_matches_the_analytic_slope_and_the_plain_value() {
        // f = 2 |p - q| (d^2 - 1) / d^2 ; d = 2 -> 1.5 |p - q|.
        let r = depolarizing_diamond_u(2, m(0.2, 0.01), m(0.6, 0.02)).unwrap();
        let plain = pauli::depolarizing_diamond(2, 0.2_f64, 0.6).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        let want = 1.5 * libm::hypot(0.01, 0.02);
        assert!(
            (r.std_dev - want).abs() <= 1e-6 * want,
            "{} {want}",
            r.std_dev
        );
        let r = dephasing_diamond_u(2, m(0.2, 0.01), m(0.6, 0.02)).unwrap();
        let plain = pauli::dephasing_diamond(2, 0.2_f64, 0.6).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        assert!(r.std_dev.is_finite() && r.std_dev > 0.0);
    }

    #[test]
    fn discrimination_matches_a_finite_difference_of_the_plain_function() {
        let (pr, p, q) = (0.5_f64, 0.2_f64, 0.6_f64);
        let r = depolarizing_discrimination_u(m(pr, 0.01), 2, m(p, 0.02), m(q, 0.03)).unwrap();
        let f = |a: f64, b: f64, c: f64| discrim::depolarizing_discrimination(a, 2, b, c).unwrap();
        assert_eq!(r.value.to_bits(), f(pr, p, q).to_bits());
        let h = 1e-6;
        let sl = |a: f64, b: f64, c: f64, k: usize| {
            let (mut u, mut w) = ([a, b, c], [a, b, c]);
            u[k] += h;
            w[k] -= h;
            (f(u[0], u[1], u[2]) - f(w[0], w[1], w[2])) / (2.0 * h)
        };
        let su = [0.01, 0.02, 0.03];
        let want = (0..3)
            .map(|k| (sl(pr, p, q, k) * su[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            (r.std_dev - want).abs() <= 1e-6 * want,
            "{} {want}",
            r.std_dev
        );
    }

    #[test]
    fn a_corner_gives_an_error_and_a_bad_input_gives_the_plain_error() {
        let r = depolarizing_diamond_u(2, m(0.4, 0.01), m(0.4, 0.01));
        assert!(matches!(r, Err(UncertainFailure::Propagation(_))));
        let r = depolarizing_diamond_u(0, m(0.4, 0.01), m(0.5, 0.01));
        assert!(matches!(r, Err(UncertainFailure::Input(_))));
        let r = depolarizing_diamond_u(2, m(0.4, 0.0), m(0.5, 0.0)).unwrap();
        assert_eq!(r.std_dev, 0.0);
    }
}
