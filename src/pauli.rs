//! The diamond-norm distances of Pauli-diagonal maps: Pauli channels, qubit channels given by
//! the diagonal of their Pauli transfer matrix, and depolarizing channels. All exact.
//!
//! Status: implemented. Row `PAULI-DIAGONAL-CHANNELS`; tests in `tests/pauli.rs`,
//! specification in `spec/pauli.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn pauli_diagonal_diamond<T: Float>(n: usize, c: &[T]) -> Result<T, Error>
//! pub fn pauli_channel_diamond<T: Float>(n: usize, p: &[T], q: &[T]) -> Result<T, Error>
//! pub fn qubit_ptm_diamond<T: Float>(a: &[T], b: &[T]) -> Result<T, Error>
//! pub fn depolarizing_diamond<T: Float>(d: usize, p: T, q: T) -> Result<T, Error>
//! ```

//!
//! Meaning: the map `X -> sum_P c_P P X P^dagger` over the `4^n` Pauli strings `P` of `n` qubits
//! (index order: one base-4 digit per qubit, `I, X, Y, Z` = 0, 1, 2, 3, the first qubit most
//! significant) has the diamond norm `sum_P |c_P|` for every real `c` (`PLAN.md`, section
//! "Pauli-diagonal maps": the two Choi bounds meet). So two Pauli channels `p`, `q` have the
//! distance `sum_P |p_P - q_P|`. A qubit Pauli channel with the Pauli transfer diagonal
//! `(1, l_x, l_y, l_z)` has `p_I = (1 + l_x + l_y + l_z) / 4`, `p_X = (1 + l_x - l_y - l_z) / 4`,
//! `p_Y = (1 - l_x + l_y - l_z) / 4`, `p_Z = (1 - l_x - l_y + l_z) / 4`. The depolarizing channel
//! `rho -> (1 - p) rho + p Tr(rho) I / d` of dimension `d` is Weyl-diagonal with the weights
//! `1 - p + p / d^2` and `p / d^2` (`d^2 - 1` times), so two of them have the distance
//! `2 |p - q| (d^2 - 1) / d^2`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `n` in
//! `1..=4` (else `invalid("n", ..)`); `c` exactly `4^n` finite values (else `invalid("c", ..)`);
//! `p` and `q` exactly `4^n` values each, each finite in `[0, 1]` (else `invalid("p", ..)`,
//! `invalid("q", ..)`; the sum is not checked: the formula holds for every real weight);
//! `a` and `b` exactly 3 finite values (`l_x, l_y, l_z`; else `invalid("a", ..)`,
//! `invalid("b", ..)`); `d` in `1..=MAX_DIM` (`check_dim`, `"d"`); `p`, `q` of
//! `depolarizing_diamond` finite (any real value; else `invalid("p", ..)`, `invalid("q", ..)`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::get_real`, not indexing). Sums run in index
//! order, one term after the other.
//!
//! ```text
//! pauli_diagonal_diamond: s = sum_k |c_k|
//! pauli_channel_diamond:  s = sum_k |p_k - q_k|
//! qubit_ptm_diamond:      x = a_0 - b_0, y = a_1 - b_1, z = a_2 - b_2;
//!                         s = |(x + y) + z| + |(x - y) - z| + |(y - x) - z| + |(z - x) - y|
//!                         (summed in this order); result s * 0.25
//! depolarizing_diamond:   g = |p - q|; f = d^2 (from_usize); result (g + g) * ((f - 1) / f)
//! ```

use crate::error::{Error, check_dim, invalid};
use crate::float::Float;
use crate::matrix::get_real;

fn pauli_count(n: usize) -> Result<usize, Error> {
    if !(1..=4).contains(&n) {
        return Err(invalid("n", "must be in 1..=4"));
    }
    Ok((0..n).fold(1, |m, _| m * 4))
}

fn check_reals<T: Float>(name: &'static str, a: &[T], len: usize) -> Result<(), Error> {
    if a.len() != len {
        return Err(invalid(name, "has the wrong length"));
    }
    if !a.iter().all(|v| v.is_finite()) {
        return Err(invalid(name, "each entry must be finite"));
    }
    Ok(())
}

fn check_probabilities<T: Float>(name: &'static str, a: &[T], len: usize) -> Result<(), Error> {
    check_reals(name, a, len)?;
    if !a.iter().all(|&v| v >= T::ZERO && v <= T::ONE) {
        return Err(invalid(name, "each entry must be in [0, 1]"));
    }
    Ok(())
}

/// The exact diamond norm `sum_P |c_P|` of `X -> sum_P c_P P X P^dagger`.
///
/// `n` must be in `1..=4`; `c` must contain exactly `4^n` finite real weights.
/// Negative weights are accepted, in the Pauli order described by this module.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `n` or `c`, checked in that order.
///
/// # Example
/// ```
/// let norm = ricemath_diamond::pauli::pauli_diagonal_diamond(1, &[0.5_f64, -0.5, 0.0, 0.0])?;
/// assert_eq!(norm.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
pub fn pauli_diagonal_diamond<T: Float>(n: usize, c: &[T]) -> Result<T, Error> {
    let m = pauli_count(n)?;
    check_reals("c", c, m)?;
    let mut s = T::ZERO;
    for k in 0..m {
        s = s + get_real(c, k).abs();
    }
    Ok(s)
}

/// The exact diamond distance `sum_P |p_P - q_P|` of two Pauli channels.
///
/// `n` must be in `1..=4`. Each slice must have `4^n` finite entries in `[0, 1]`.
/// The sums of the entries are not checked.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `n`, `p` or `q`, in that order.
///
/// # Example
/// ```
/// let d = ricemath_diamond::pauli::pauli_channel_diamond(
///     1, &[1.0_f64, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.0, 0.0])?;
/// assert_eq!(d.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
pub fn pauli_channel_diamond<T: Float>(n: usize, p: &[T], q: &[T]) -> Result<T, Error> {
    let m = pauli_count(n)?;
    check_probabilities("p", p, m)?;
    check_probabilities("q", q, m)?;
    let mut s = T::ZERO;
    for k in 0..m {
        s = s + (get_real(p, k) - get_real(q, k)).abs();
    }
    Ok(s)
}

/// The exact distance of qubit maps with Pauli transfer diagonals `(1, a)` and `(1, b)`.
///
/// For `(x, y, z) = a - b`, returns
/// `(|x+y+z| + |x-y-z| + |y-x-z| + |z-x-y|) / 4`.
/// Each slice must contain exactly three finite real values; no positivity check is made.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a` or `b`, in that order.
///
/// # Example
/// ```
/// let d = ricemath_diamond::pauli::qubit_ptm_diamond(&[1.0_f64; 3], &[0.0; 3])?;
/// assert_eq!(d.to_bits(), 1.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
pub fn qubit_ptm_diamond<T: Float>(a: &[T], b: &[T]) -> Result<T, Error> {
    check_reals("a", a, 3)?;
    check_reals("b", b, 3)?;
    let x = get_real(a, 0) - get_real(b, 0);
    let y = get_real(a, 1) - get_real(b, 1);
    let z = get_real(a, 2) - get_real(b, 2);
    let mut s = ((x + y) + z).abs();
    s = s + ((x - y) - z).abs();
    s = s + ((y - x) - z).abs();
    s = s + ((z - x) - y).abs();
    Ok(s * T::from_f64(0.25))
}

/// The exact distance `2 |p - q| (d^2 - 1) / d^2` of depolarizing maps.
///
/// A map acts as `rho -> (1-p) rho + p Tr(rho) I/d`.
/// `d` must be in `1..=MAX_DIM`; `p` and `q` may be any finite real values.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, `p` or `q`, in that order.
///
/// # Example
/// ```
/// let d = ricemath_diamond::pauli::depolarizing_diamond(2, 0.0_f64, 1.0)?;
/// assert_eq!(d.to_bits(), 1.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
pub fn depolarizing_diamond<T: Float>(d: usize, p: T, q: T) -> Result<T, Error> {
    check_dim("d", d)?;
    check_reals("p", &[p], 1)?;
    check_reals("q", &[q], 1)?;
    let g = (p - q).abs();
    let f = T::from_usize(d * d);
    Ok((g + g) * ((f - T::ONE) / f))
}
