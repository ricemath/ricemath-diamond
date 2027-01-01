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

/// Tells how far apart two Pauli channels are, with a standard deviation.
///
/// # Usage
///
/// `n` is an exact qubit count in `1..=4`. Each list contains `4^n` measured,
/// dimensionless probabilities in Pauli order. All input errors are independent;
/// normalized probabilities with correlated errors require propagation by the caller.
/// The value equals [`pauli::pauli_channel_diamond`] bit for bit.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::pauli_channel_diamond_u;
/// let p = [Measured::new(0.2, 0.001).unwrap(); 4];
/// let q = [Measured::new(0.3, 0.002).unwrap(); 4];
/// let result = pauli_channel_diamond_u(1, &p, &q).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::pauli_channel_diamond`], [`depolarizing_diamond_u`].
///
/// # Errors
///
/// [`UncertainFailure::Input`] follows the plain function's validation order.
/// [`UncertainFailure::Propagation`] means an uncertain input is at `p_i = q_i`,
/// or the propagated standard deviation is not finite. Exact ties are accepted.
/// A two-standard-deviation interval beyond `[0, 1]` gives a near-limit warning.
///
/// Precision: the value is bit-identical to the plain f64 result. Away from ties,
/// each derivative has magnitude one; the standard deviation is the first-order
/// independent-input quadrature sum, accumulated with `libm::hypot`.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pauli_channel_diamond_u`.
/// - No outside source: the method is a definition or is derived here.
pub fn pauli_channel_diamond_u(
    n: usize,
    p: &[Measured<f64>],
    q: &[Measured<f64>],
) -> Result<Uncertain<f64>, UncertainFailure> {
    use num_core::measured::{Unavailable, Warning, WarningKind};

    if !(1..=4).contains(&n) {
        return Err(UncertainFailure::Input(crate::error::invalid(
            "n",
            "must be in 1..=4",
        )));
    }
    let count = (0..n).fold(1, |m, _| m * 4);
    let mut pv = [0.0; crate::MAX_DIM * crate::MAX_DIM];
    let mut qv = pv;
    for (name, inputs, values) in [("p", p, &mut pv), ("q", q, &mut qv)] {
        if inputs.len() != count {
            return Err(UncertainFailure::Input(crate::error::invalid(
                name,
                "has the wrong length",
            )));
        }
        for (input, value) in inputs.iter().zip(values.iter_mut()) {
            if !(0.0..=1.0).contains(&input.value()) {
                return Err(UncertainFailure::Input(crate::error::invalid(
                    name,
                    "each entry must be in [0, 1]",
                )));
            }
            *value = input.value();
        }
    }
    let value = pauli::pauli_channel_diamond(
        n,
        pv.get(..count).unwrap_or_default(),
        qv.get(..count).unwrap_or_default(),
    )
    .map_err(UncertainFailure::Input)?;
    let unavailable = || {
        UncertainFailure::Propagation(UncertainError::Unavailable(Unavailable {
            reason: "no single finite slope or standard deviation at this input",
        }))
    };
    let mut std_dev = 0.0;
    for (a, b) in p.iter().zip(q) {
        if crate::float::Float::abs(a.value() - b.value()) <= 0.0
            && (a.std_dev() > 0.0 || b.std_dev() > 0.0)
        {
            return Err(unavailable());
        }
        std_dev = libm::hypot(std_dev, a.std_dev());
        std_dev = libm::hypot(std_dev, b.std_dev());
    }
    if !std_dev.is_finite() {
        return Err(unavailable());
    }
    let warning = [("p", p), ("q", q)].into_iter().find_map(|(name, inputs)| {
        inputs
            .iter()
            .any(|m| {
                m.std_dev() > 0.0
                    && (m.value() - 2.0 * m.std_dev() < 0.0 || m.value() + 2.0 * m.std_dev() > 1.0)
            })
            .then_some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            })
    });
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Gives the norm of independently measured signed Pauli coefficients.
///
/// # Usage
///
/// `n` is exact in `1..=4`; `c` contains `4^n` dimensionless coefficients.
/// Independent errors are required; correlated coefficients need caller propagation.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::pauli_diagonal_diamond_u;
/// let c = [Measured::new(-0.2, 0.001).unwrap(); 4];
/// let result = pauli_diagonal_diamond_u(1, &c).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::pauli_diagonal_diamond`], [`pauli_channel_diamond_u`].
///
/// # Errors
///
/// [`UncertainFailure::Input`] follows the plain validation order.
/// [`UncertainFailure::Propagation`] means an uncertain coefficient is zero,
/// or the combined deviation is not finite.
///
/// Precision: the value is bit-identical to the plain f64 result. Each nonzero
/// coefficient has derivative magnitude one; deviations use `libm::hypot`.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#pauli_diagonal_diamond_u`.
/// - No outside source: the method is a definition or is derived here.
pub fn pauli_diagonal_diamond_u(
    n: usize,
    c: &[Measured<f64>],
) -> Result<Uncertain<f64>, UncertainFailure> {
    if !(1..=4).contains(&n) {
        return Err(UncertainFailure::Input(crate::error::invalid(
            "n",
            "must be in 1..=4",
        )));
    }
    let count = (0..n).fold(1, |m, _| m * 4);
    if c.len() != count {
        return Err(UncertainFailure::Input(crate::error::invalid(
            "c",
            "has the wrong length",
        )));
    }
    let mut values = [0.0; crate::MAX_DIM * crate::MAX_DIM];
    for (input, value) in c.iter().zip(values.iter_mut()) {
        *value = input.value();
    }
    let value = pauli::pauli_diagonal_diamond(n, values.get(..count).unwrap_or_default())
        .map_err(UncertainFailure::Input)?;
    let mut std_dev = 0.0;
    for input in c {
        if crate::float::Float::abs(input.value()) <= 0.0 && input.std_dev() > 0.0 {
            return Err(no_derivative());
        }
        std_dev = libm::hypot(std_dev, input.std_dev());
    }
    if !std_dev.is_finite() {
        return Err(no_derivative());
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

/// An unavailable derivative or overflowing combined deviation.
fn no_derivative() -> UncertainFailure {
    UncertainFailure::Propagation(UncertainError::Unavailable(
        num_core::measured::Unavailable {
            reason: "no single finite slope or standard deviation at this input",
        },
    ))
}

/// Gives a Weyl channel distance for independent measured probabilities.
///
/// # Usage
///
/// `d` is exact in `1..=MAX_DIM`; both lists contain `d^2` dimensionless
/// weights in `[0, 1]`. Correlated normalized weights need caller propagation.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::weyl_channel_diamond_u;
/// let p = [Measured::new(0.2, 0.001).unwrap(); 9];
/// let q = [Measured::new(0.3, 0.002).unwrap(); 9];
/// let result = weyl_channel_diamond_u(3, &p, &q).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::weyl_channel_diamond`], [`pauli_channel_diamond_u`].
///
/// # Errors
///
/// [`UncertainFailure::Input`] follows the plain validation order.
/// [`UncertainFailure::Propagation`] means an uncertain weight is at a tie,
/// or the combined deviation is not finite. Exact ties are accepted.
/// A two-standard-deviation interval outside `[0, 1]` gives a near-limit warning.
///
/// Precision: the value is bit-identical to the plain f64 result. Each weight
/// away from a tie has derivative magnitude one; deviations use `libm::hypot`.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#weyl_channel_diamond_u`.
/// - No outside source: the method is a definition or is derived here.
pub fn weyl_channel_diamond_u(
    d: usize,
    p: &[Measured<f64>],
    q: &[Measured<f64>],
) -> Result<Uncertain<f64>, UncertainFailure> {
    use num_core::measured::{Warning, WarningKind};

    crate::error::check_dim("d", d).map_err(UncertainFailure::Input)?;
    let count = d * d;
    let mut pv = [0.0; crate::MAX_DIM * crate::MAX_DIM];
    let mut qv = pv;
    for (name, inputs, values) in [("p", p, &mut pv), ("q", q, &mut qv)] {
        if inputs.len() != count {
            return Err(UncertainFailure::Input(crate::error::invalid(
                name,
                "has the wrong length",
            )));
        }
        for (input, value) in inputs.iter().zip(values.iter_mut()) {
            if !(0.0..=1.0).contains(&input.value()) {
                return Err(UncertainFailure::Input(crate::error::invalid(
                    name,
                    "each entry must be in [0, 1]",
                )));
            }
            *value = input.value();
        }
    }
    let value = pauli::weyl_channel_diamond(
        d,
        pv.get(..count).unwrap_or_default(),
        qv.get(..count).unwrap_or_default(),
    )
    .map_err(UncertainFailure::Input)?;
    let mut std_dev = 0.0;
    for (a, b) in p.iter().zip(q) {
        if crate::float::Float::abs(a.value() - b.value()) <= 0.0
            && (a.std_dev() > 0.0 || b.std_dev() > 0.0)
        {
            return Err(no_derivative());
        }
        std_dev = libm::hypot(std_dev, a.std_dev());
        std_dev = libm::hypot(std_dev, b.std_dev());
    }
    if !std_dev.is_finite() {
        return Err(no_derivative());
    }
    let warning = [("p", p), ("q", q)].into_iter().find_map(|(name, inputs)| {
        inputs
            .iter()
            .any(|m| {
                m.std_dev() > 0.0
                    && (m.value() - 2.0 * m.std_dev() < 0.0 || m.value() + 2.0 * m.std_dev() > 1.0)
            })
            .then_some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            })
    });
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Gives a qubit PTM distance for independent measured diagonal entries.
///
/// # Usage
///
/// Each array contains the three dimensionless diagonal entries, in x, y, z
/// order. All six errors must be independent.
///
/// # Examples
///
/// ```
/// use num_core::measured::Measured;
/// use ricemath_diamond::uncertain::qubit_ptm_diamond_u;
/// let a = [0.6, 0.2, 0.1].map(|v| Measured::new(v, 0.001).unwrap());
/// let b = [Measured::new(0.0, 0.001).unwrap(); 3];
/// let result = qubit_ptm_diamond_u(&a, &b).unwrap();
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`pauli::qubit_ptm_diamond`], [`pauli_channel_diamond_u`].
///
/// # Errors
///
/// [`UncertainFailure::Input`] if the plain values are invalid.
/// [`UncertainFailure::Propagation`] if an uncertain input has no single finite slope.
///
/// Precision: the value is bit-identical to the plain f64 function. The standard
/// deviation uses first-order independent-input propagation with checked numerical slopes.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#qubit_ptm_diamond_u`.
/// - No outside source: the method is a definition or is derived here.
pub fn qubit_ptm_diamond_u(
    a: &[Measured<f64>; 3],
    b: &[Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainFailure> {
    let [ax, ay, az] = *a;
    let [bx, by, bz] = *b;
    propagate(
        |x: &[f64; 6]| {
            pauli::qubit_ptm_diamond(
                &[get_real(x, 0), get_real(x, 1), get_real(x, 2)],
                &[get_real(x, 3), get_real(x, 4), get_real(x, 5)],
            )
        },
        &["a_x", "a_y", "a_z", "b_x", "b_y", "b_z"],
        &[ax, ay, az, bx, by, bz],
    )
}
