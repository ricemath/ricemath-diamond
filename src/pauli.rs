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

use crate::Complex;
use crate::error::{Error, check_dim, invalid};
use crate::float::Float;
use crate::matrix::{get_real, set};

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

/// Gives the exact diamond norm of a map built from Pauli operations with weights. Use it when you
/// hold the weights, which may be negative, such as for a difference of two channels.
///
/// The exact diamond norm `sum_P |c_P|` of `X -> sum_P c_P P X P^dagger`.
///
/// # Usage
///
/// Use for real coefficients of a Pauli-diagonal map; use [`pauli_channel_diamond`]
/// for two channel probability lists. `n` is a qubit count in `1..=4`.
/// `c` has exactly `4^n` finite, dimensionless weights; negative weights are accepted.
/// Use base-4 Pauli order `I, X, Y, Z`, with the first qubit most significant.
/// Do not interpret `n` as the Hilbert-space dimension or require `c` to sum to one.
/// The result is the diamond norm, without the factor one half used in some distance conventions.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n` outside `1..=4`; then for `c` with a length other
/// than `4^n` or a non-finite entry.
///
/// # Examples
/// ```
/// use ricemath_diamond::pauli_diagonal_diamond;
/// let norm = pauli_diagonal_diamond(1, &[0.5_f64, -0.5, 0.0, 0.0])?;
/// assert_eq!(norm.to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`pauli_channel_diamond`] does the same for two lists of probabilities.
/// [`crate::diamond_bounds`] handles general maps, and its two limits meet for this kind of map.
/// See the [Pauli group](https://en.wikipedia.org/wiki/Pauli_group).
///
/// # See also
///
/// - [`pauli_channel_diamond`]: compares probability lists.
/// - [`crate::diamond_bounds`]: handles general Choi matrices.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#pauli_diagonal_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn pauli_diagonal_diamond<T: Float>(n: usize, c: &[T]) -> Result<T, Error> {
    let m = pauli_count(n)?;
    check_reals("c", c, m)?;
    let mut s = T::ZERO;
    for k in 0..m {
        s = s + get_real(c, k).abs();
    }
    Ok(s)
}

/// Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance
/// for each Pauli error.
///
/// The exact diamond distance `sum_P |p_P - q_P|` of two Pauli channels.
///
/// # Usage
///
/// Use for two Pauli channels; use [`pauli_diagonal_diamond`] for signed map coefficients.
/// `n` is a qubit count in `1..=4`; each slice has exactly `4^n` finite probabilities in `[0, 1]`.
/// Use base-4 Pauli order `I, X, Y, Z`, with the first qubit most significant.
/// Probabilities and the result are dimensionless. Supply normalized distributions:
/// their sums are not checked. The result is the full diamond distance, not half of it.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n` outside `1..=4`; then for `p` or `q` with a length
/// other than `4^n`, a non-finite entry, or an entry outside `[0, 1]`, in that order.
///
/// # Examples
/// ```
/// use ricemath_diamond::pauli_channel_diamond;
/// let d = pauli_channel_diamond(
///     1, &[1.0_f64, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.0, 0.0])?;
/// assert_eq!(d.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`pauli_diagonal_diamond`] for signed weights and [`qubit_ptm_diamond`] for transfer
/// diagonals. [`crate::pauli_twirl`] makes the probabilities from a Choi matrix. For two
/// depolarizing channels, [`depolarizing_diamond`] is simpler. See the [Pauli
/// group](https://en.wikipedia.org/wiki/Pauli_group).
///
/// # See also
///
/// - [`pauli_diagonal_diamond`]: accepts signed coefficients.
/// - [`qubit_ptm_diamond`]: accepts transfer diagonals.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#pauli_channel_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn pauli_channel_diamond<T: Float>(n: usize, p: &[T], q: &[T]) -> Result<T, Error> {
    channel_distance(pauli_count(n)?, p, q)
}

fn channel_distance<T: Float>(m: usize, p: &[T], q: &[T]) -> Result<T, Error> {
    check_probabilities("p", p, m)?;
    check_probabilities("q", q, m)?;
    let mut s = T::ZERO;
    for k in 0..m {
        s = s + (get_real(p, k) - get_real(q, k)).abs();
    }
    Ok(s)
}

/// Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal
/// numbers each. Use it when your data is in this transfer-matrix form.
///
/// The exact distance of qubit maps with Pauli transfer diagonals `(1, a)` and `(1, b)`.
///
/// # Usage
///
/// Use for qubit Pauli transfer diagonals; use [`pauli_channel_diamond`] for Pauli probabilities.
/// `a` and `b` each have exactly three finite, dimensionless real values in `X, Y, Z` order.
/// Supply only the non-identity diagonal entries; the identity entry is fixed at one.
/// These describe Pauli-diagonal maps, not general transfer matrices with off-diagonal terms.
/// No positivity check is made. The result is the full diamond distance, not half of it.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `a` or `b` with a length other than three or a
/// non-finite entry; `a` is checked first.
///
/// # Examples
/// ```
/// use ricemath_diamond::qubit_ptm_diamond;
/// let d = qubit_ptm_diamond(&[1.0_f64; 3], &[0.0; 3])?;
/// assert_eq!(d.to_bits(), 1.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`pauli_channel_diamond`] takes the four probabilities instead. [`depolarizing_diamond`] covers
/// uniform mixing in any supported dimension. See [Pauli
/// matrices](https://en.wikipedia.org/wiki/Pauli_matrices).
///
/// # See also
///
/// - [`pauli_channel_diamond`]: accepts probability lists.
/// - [`depolarizing_diamond`]: handles uniform mixing in any supported dimension.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#qubit_ptm_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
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

/// Tells you how far apart two depolarizing channels are. These channels blur a state toward the
/// fully mixed state by a weight. Use it to compare two noise levels.
///
/// The exact distance `2 |p - q| (d^2 - 1) / d^2` of depolarizing maps.
///
/// # Usage
///
/// Use for maps `rho -> (1-p) rho + p Tr(rho) I/d`; use [`qubit_ptm_diamond`]
/// for general qubit Pauli transfer diagonals. `d` is a dimension in `1..=MAX_DIM`, not a qubit count.
/// `p` and `q` may be any finite, dimensionless real values; physicality is not checked.
/// Here `p` is the mixing weight toward `I/d`, not a non-identity Pauli probability.
/// The result is the full dimensionless diamond distance; `d = 1` gives zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM`, or a non-finite `p` or `q`,
/// checked in that order.
///
/// # Examples
/// ```
/// use ricemath_diamond::depolarizing_diamond;
/// let d = depolarizing_diamond(2, 0.0_f64, 1.0)?;
/// assert_eq!(d.to_bits(), 1.5_f64.to_bits());
/// # Ok::<(), ricemath_diamond::Error>(())
/// ```
///
/// # How it fits
///
/// [`qubit_ptm_diamond`] and [`pauli_channel_diamond`] handle other Pauli noise.
/// [`crate::discrim::depolarizing_discrimination`] gives the best chance to tell two such channels
/// apart. See the [quantum depolarizing
/// channel](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel).
///
/// # See also
///
/// - [`qubit_ptm_diamond`]: handles general qubit diagonals.
/// - [`pauli_channel_diamond`]: handles general Pauli probabilities.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#depolarizing_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn depolarizing_diamond<T: Float>(d: usize, p: T, q: T) -> Result<T, Error> {
    check_dim("d", d)?;
    check_reals("p", &[p], 1)?;
    check_reals("q", &[q], 1)?;
    let g = (p - q).abs();
    let f = T::from_usize(d * d);
    Ok((g + g) * ((f - T::ONE) / f))
}
/// Tells you how far apart two Weyl channels are, for any dimension `d`. A Weyl channel applies one
/// of `d^2` shift-and-phase operations at random. It is the dimension-`d` form of
/// [`pauli_channel_diamond`].
///
/// Exact diamond distance of Weyl maps with weights at index `x d + z`.
/// # Usage
/// For `d` in `1..=MAX_DIM`, supply `d^2` finite weights; normalization is a precondition.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid dimensions, lengths or weights outside `[0, 1]`.
/// # Examples
/// ```
/// use ricemath_diamond::pauli::weyl_channel_diamond;
/// assert!(weyl_channel_diamond(1, &[1.0], &[1.0]).unwrap() < 1e-15);
/// ```
/// # How it fits
/// [`pauli_channel_diamond`] covers qubits. [`weyl_channel_choi`] gives the Choi matrix of a Weyl
/// channel. See [generalizations of Pauli
/// matrices](https://en.wikipedia.org/wiki/Generalizations_of_Pauli_matrices).
/// # See also
/// [`weyl_channel_choi`], [`pauli_channel_diamond`].
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `p` and `q` are `d^2` dimensionless
/// probabilities in `[0, 1]` at index `x d + z`; the result is dimensionless in `[0, 2]`.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#weyl_channel_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn weyl_channel_diamond<T: Float>(d: usize, p: &[T], q: &[T]) -> Result<T, Error> {
    check_dim("d", d)?;
    channel_distance(d * d, p, q)
}

/// Tells you how far apart two dephasing channels are. These channels keep the diagonal of a state
/// and shrink the rest by a weight. Use it to compare two dephasing noise levels.
///
/// Exact diamond distance of `rho -> (1 - p) rho + p diag(rho)` maps.
/// # Usage
/// Returns `2 |p - q| (d - 1) / d`, also for finite signed parameters.
/// # Errors
/// Returns [`Error::InvalidInput`] for `d` outside `1..=MAX_DIM` or nonfinite `p`, `q`.
/// # Examples
/// ```
/// use ricemath_diamond::pauli::dephasing_diamond;
/// assert!(dephasing_diamond(2, 0.0, 1.0).unwrap() > 0.99);
/// ```
/// # How it fits
/// [`depolarizing_diamond`] is the matching function for depolarizing noise.
/// [`weyl_channel_diamond`] covers general Weyl channels. See
/// [dephasing](https://en.wikipedia.org/wiki/Dephasing).
/// # See also
/// [`weyl_channel_diamond`], [`depolarizing_diamond`].
///
/// Units, range and layout: `d` is a count in `1..=MAX_DIM`; `p` and `q` are dimensionless finite
/// parameters; the result is dimensionless, `2 |p - q| (d - 1) / d`.
///
/// # References
///
/// - Method: `docs/methods/pauli.md#dephasing_diamond`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn dephasing_diamond<T: Float>(d: usize, p: T, q: T) -> Result<T, Error> {
    check_dim("d", d)?;
    check_reals("p", &[p], 1)?;
    check_reals("q", &[q], 1)?;
    let g = (p - q).abs();
    let f = T::from_usize(d);
    Ok((g + g) * ((f - T::ONE) / f))
}

/// Gives the Choi matrix of a Weyl channel for dimension 1 to 4. Use it to feed such a channel to
/// the bound functions.
///
/// Input-first Choi matrix of a Weyl map, `W = S^x C^z`, index `x d + z`.
/// # Usage
/// `S|i> = |i+1 mod d>` and `C|i> = exp(2 pi i i/d)|i>`.
/// For `d` in `1..=4`, supply `d^2` finite weights in `[0, 1]` and `d^4` output entries.
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `d`, `p` or short `out`, in argument order.
/// # Examples
/// ```
/// use ricemath_diamond::{Complex, pauli::weyl_channel_choi};
/// let mut j = [Complex::zero(); 1];
/// weyl_channel_choi(1, &[1.0], &mut j).unwrap();
/// assert!(j[0].re > 0.99);
/// ```
/// # How it fits
/// [`weyl_channel_diamond`] gives the exact distance of two such channels.
/// [`crate::choi_output_trace`] can check the result. See [generalizations of Pauli
/// matrices](https://en.wikipedia.org/wiki/Generalizations_of_Pauli_matrices).
/// # See also
/// [`weyl_channel_diamond`], [`crate::choi_output_trace`].
///
/// Units, range and layout: `d` is a count in `1..=4`; `p` is `d^2` dimensionless probabilities in
/// `[0, 1]` at index `x d + z`; `out[..d^4]` is the row-major, input-first Choi matrix
/// (dimensionless).
///
/// # References
///
/// - Method: `docs/methods/pauli.md#weyl_channel_choi`.
/// - Watrous (2018) The Theory of Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
pub fn weyl_channel_choi<T: Float>(d: usize, p: &[T], out: &mut [Complex<T>]) -> Result<(), Error> {
    if !(1..=4).contains(&d) {
        return Err(invalid("d", "must be in 1..=4"));
    }
    check_probabilities("p", p, d * d)?;
    crate::error::check_room("out", out.len(), d * d * d * d)?;
    for row in 0..d * d {
        let (i, a) = (row / d, row % d);
        let x = (a + d - i) % d;
        for col in 0..d * d {
            let (j, b) = (col / d, col % d);
            let mut s = Complex::zero();
            if x == (b + d - j) % d {
                for z in 0..d {
                    let tau_z = T::from_f64(core::f64::consts::TAU) * T::from_usize(z);
                    let angle = tau_z * (T::from_usize(i) - T::from_usize(j)) / T::from_usize(d);
                    let phase = if z == 0 || i == j {
                        Complex::one()
                    } else {
                        Complex::new(angle.cos(), angle.sin())
                    };
                    s = s + phase.scale(get_real(p, x * d + z));
                }
            }
            set(out, row * d * d + col, s);
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/pauli.rs"]
mod forms;
pub use forms::*;
