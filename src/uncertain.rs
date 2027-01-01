//! Forms with a standard deviation for the functions that take plain real numbers.
//!
//! Each `NAME_u` takes [`Measured`] inputs and gives an [`Uncertain`] result. The first-order rule
//! `s^2 = sum (df/dx_i s_i)^2` holds for independent inputs. The value is the result of the plain
//! function, bit for bit. The slopes come from central differences (`numeric_slope`), and a slope
//! that is not a single finite number gives an error and never a wrong number.

use core::fmt;

use num_core::measured::{Measured, Uncertain, UncertainError};

use crate::error::Error;
use crate::matrix::get_real;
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
        std_dev: get_real(&s, 0),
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
/// Precision: the value is bit-identical to the plain f64 function. The standard deviation
/// uses first-order independent-input propagation with checked numerical slopes.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#depolarizing_discrimination_u`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn depolarizing_discrimination_u(
    prior: Measured<f64>,
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 3]| {
            discrim::depolarizing_discrimination(get_real(x, 0), d, get_real(x, 1), get_real(x, 2))
        },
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
/// Precision: the value is bit-identical to the plain f64 function. The standard deviation
/// uses first-order independent-input propagation with checked numerical slopes.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#depolarizing_diamond_u`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn depolarizing_diamond_u(
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 2]| pauli::depolarizing_diamond(d, get_real(x, 0), get_real(x, 1)),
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
/// Precision: the value is bit-identical to the plain f64 function. The standard deviation
/// uses first-order independent-input propagation with checked numerical slopes.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#dephasing_diamond_u`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn dephasing_diamond_u(
    d: usize,
    p: Measured<f64>,
    q: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainFailure> {
    propagate(
        |x: &[f64; 2]| pauli::dephasing_diamond(d, get_real(x, 0), get_real(x, 1)),
        &["p", "q"],
        &[p, q],
    )
}
