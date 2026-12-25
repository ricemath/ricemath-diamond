//! Choi matrices: of a map in Kraus form, of a unitary channel, and the partial trace over the
//! output (the trace-preservation check `Tr_out J = I`).
//!
//! Status: implemented. Row `CHOI-MATRICES` writes this module and its test file
//! `tests/choi.rs`, and sets `status: implemented` in `spec/choi.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn choi_from_kraus<T: Float>(d_in: usize, d_out: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn choi_of_unitary<T: Float>(d: usize, u: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! pub fn choi_output_trace<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>], out: &mut [Complex<T>]) -> Result<(), Error>
//! ```
//!
//! Convention (design point C5 of `PLAN.md`): `J = sum_ij |i><j| x Phi(|i><j|)`, input first.
//! With `D = d_in d_out`, entry `J[(i d_out + a) D + (j d_out + b)] = Phi(|i><j|)_ab`. A Kraus
//! operator `K_m` is `d_out x d_in`, row-major, operator `m` at `m d_out d_in ..` of `kraus`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d_in` in `1..=MAX_DIM` (`check_dim`, `"d_in"`); `d_out` in `1..=MAX_DIM`
//! (`check_dim`, `"d_out"`); `d_in * d_out <= MAX_DIM` (else `invalid("d_out", ..)`);
//! `kraus` not empty, a multiple of `d_in * d_out` entries, each finite (else
//! `invalid("kraus", ..)`); `d` in `1..=MAX_DIM` and `d * d <= MAX_DIM` (else `invalid("d", ..)`);
//! `u` unitary `d x d` (`check_unitary`, `"u"`); `j` exactly `D * D` finite entries
//! (`check_values`, `"j"`; any matrix, not only Hermitian); `out` at least `D * D` entries
//! (`d_in * d_in` for `choi_output_trace`; `check_room`, `"out"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set}`, not indexing):
//!
//! ```text
//! choi_from_kraus:   out[(i d_out + a) D + (j d_out + b)] = sum_m K_m[a][i] * conj(K_m[b][j])
//!                    (m ascending, the sum starts at 0 and adds one term after the other)
//! choi_of_unitary:   out[(i d + a) d^2 + (j d + b)] = u[a][i] * conj(u[b][j])
//! choi_output_trace: out[i d_in + k] = sum_a j[(i d_out + a) D + (k d_out + a)]  (a ascending)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_room, check_unitary, check_values, invalid};
use crate::float::Float;
use crate::matrix::{get, set};
use crate::types::MAX_DIM;

/// Checks `d_in` and `d_out`, then `d_in * d_out <= MAX_DIM` (that failure is named `d_out`).
fn check_map_dims(d_in: usize, d_out: usize) -> Result<usize, Error> {
    check_dim("d_in", d_in)?;
    check_dim("d_out", d_out)?;
    let big = d_in * d_out;
    if big > MAX_DIM {
        return Err(invalid("d_out", "d_in * d_out must be at most MAX_DIM"));
    }
    Ok(big)
}

/// `kraus` is a non-empty multiple of one `d_out x d_in` operator, and every entry is finite.
fn check_kraus<T: Float>(block: usize, kraus: &[Complex<T>]) -> Result<(), Error> {
    // `is_multiple_of` is 1.87; the MSRV is 1.85. `block` is `d_in * d_out >= 1`.
    if kraus.is_empty() || kraus.len() % block != 0 {
        return Err(invalid(
            "kraus",
            "must be a non-empty multiple of d_in * d_out entries",
        ));
    }
    check_values("kraus", kraus, kraus.len())
}

/// One Choi entry: `sum_m K_m[a][i] conj(K_m[b][j])`, `m` ascending, starting at 0.
fn choi_entry<T: Float>(
    kraus: &[Complex<T>],
    d_in: usize,
    d_out: usize,
    i: usize,
    a: usize,
    j: usize,
    b: usize,
) -> Complex<T> {
    let block = d_in * d_out;
    let count = kraus.len() / block;
    let mut sum = Complex::zero();
    for m in 0..count {
        let left = get(kraus, m * block + a * d_in + i);
        let right = get(kraus, m * block + b * d_in + j);
        sum = sum + left * right.conj();
    }
    sum
}

/// Writes `J` of the Kraus list into `out[..(d_in d_out)^2]`. The inputs are already checked.
fn write_choi<T: Float>(d_in: usize, d_out: usize, kraus: &[Complex<T>], out: &mut [Complex<T>]) {
    let big = d_in * d_out;
    for i in 0..d_in {
        for a in 0..d_out {
            let row = i * d_out + a;
            for j in 0..d_in {
                for b in 0..d_out {
                    let col = j * d_out + b;
                    set(
                        out,
                        row * big + col,
                        choi_entry(kraus, d_in, d_out, i, a, j, b),
                    );
                }
            }
        }
    }
}

/// One partial-trace entry `sum_a J[(i d_out + a), (k d_out + a)]`, `a` ascending, from 0.
fn trace_entry<T: Float>(
    j: &[Complex<T>],
    d_in: usize,
    d_out: usize,
    i: usize,
    k: usize,
) -> Complex<T> {
    let big = d_in * d_out;
    let mut sum = Complex::zero();
    for a in 0..d_out {
        sum = sum + get(j, (i * d_out + a) * big + (k * d_out + a));
    }
    sum
}

/// Turns a channel, given as a list of Kraus operators, into its Choi matrix. Use it when you hold
/// a noisy process in this form and need one matrix for the other functions.
///
/// The Choi matrix `J` of a map in Kraus form, in `out[..(d_in d_out)^2]` (row-major).
///
/// # Usage
///
/// Use for a map given by Kraus operators; use [`choi_of_unitary`] for one unitary.
/// `d_in`, `d_out` are in `1..=MAX_DIM`, with product at most `MAX_DIM`.
/// `kraus` is a non-empty list of finite, row-major `d_out x d_in` blocks.
/// `out` needs at least `(d_in * d_out)^2` entries; its unused tail is unchanged.
/// The dimensionless Choi matrix is unnormalized, with input-first index `i d_out + a`.
/// Do not transpose the Kraus blocks or divide the result by `d_in`.
/// Trace preservation is not checked; use [`choi_output_trace`] to inspect it.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d_in"` when `d_in` is outside `1..=MAX_DIM`; `"d_out"` when
/// `d_out` is outside that range or `d_in * d_out > MAX_DIM`; `"kraus"` when it is empty, its
/// length is not a multiple of `d_in * d_out`, or an entry is not finite; `"out"` when it is
/// shorter than `(d_in d_out)^2`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::choi_from_kraus;
/// use ricemath_diamond::Complex;
/// let id = [
///     Complex::<f64>::one(), Complex::zero(),
///     Complex::zero(), Complex::one(),
/// ];
/// let mut out = [Complex::zero(); 16];
/// choi_from_kraus(2, 2, &id, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[12].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[15].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`choi_of_unitary`] for a single unitary. [`choi_output_trace`] checks that the channel
/// keeps the trace. Pass the matrix to [`crate::diamond_bounds`], [`crate::pauli_twirl`] or
/// [`crate::average_gate_fidelity`]. See [quantum
/// operation](https://en.wikipedia.org/wiki/Quantum_operation) and [channel-state
/// duality](https://en.wikipedia.org/wiki/Channel-state_duality).
///
/// # See also
///
/// - [`choi_of_unitary`]: constructs a unitary channel.
/// - [`choi_output_trace`]: checks the trace-preservation condition.
///
/// # References
///
/// - Method: `docs/methods/choi.md#choi_from_kraus`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn choi_from_kraus<T: Float>(
    d_in: usize,
    d_out: usize,
    kraus: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let big = check_map_dims(d_in, d_out)?;
    check_kraus(big, kraus)?;
    check_room("out", out.len(), big * big)?;
    write_choi(d_in, d_out, kraus, out);
    Ok(())
}

/// Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary
/// matrix.
///
/// The Choi matrix of the unitary channel `X -> u X u^dagger`, in `out[..d^4]` (row-major).
///
/// # Usage
///
/// Use for a unitary channel; use [`choi_from_kraus`] for several Kraus operators.
/// `d` is in `1..=MAX_DIM`, with `d * d <= MAX_DIM`; `u` has exactly `d * d`
/// finite, row-major entries, unitary within `2^-12` per entry of `u^dagger u - I`.
/// `out` needs at least `d^4` entries; its unused tail is unchanged.
/// The dimensionless Choi matrix is unnormalized and input first (`i d + a`).
/// Do not normalize it to trace one: a unitary channel's Choi trace is `d`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM` or `d * d > MAX_DIM`;
/// `"u"` when it is not a `d x d` unitary (a length other than `d * d`, a non-finite entry, or
/// `u^dagger u` farther than `2^-12` from `I`); `"out"` when it is shorter than `d^4`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::choi_of_unitary;
/// use ricemath_diamond::Complex;
/// let id = [
///     Complex::<f64>::one(), Complex::zero(),
///     Complex::zero(), Complex::one(),
/// ];
/// let mut out = [Complex::zero(); 16];
/// choi_of_unitary(2, &id, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[12].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[15].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[0].im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Use [`choi_from_kraus`] for a channel with several Kraus operators. Pass the result to
/// [`crate::diamond_distance_bounds`], [`crate::average_gate_fidelity`] or [`crate::pauli_twirl`].
/// For two unitary gates, [`crate::unitary_diamond_qubit`] gives the exact distance with no Choi
/// matrix. See [channel-state duality](https://en.wikipedia.org/wiki/Channel-state_duality).
///
/// # See also
///
/// - [`choi_from_kraus`]: accepts several Kraus operators.
/// - [`choi_output_trace`]: traces out the output.
///
/// # References
///
/// - Method: `docs/methods/choi.md#choi_of_unitary`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn choi_of_unitary<T: Float>(
    d: usize,
    u: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    check_dim("d", d)?;
    let big = d * d;
    if big > MAX_DIM {
        return Err(invalid("d", "d * d must be at most MAX_DIM"));
    }
    check_unitary("u", d, u)?;
    check_room("out", out.len(), big * big)?;
    // The same sum as one Kraus operator, so the bits match `choi_from_kraus`.
    write_choi(d, d, u, out);
    Ok(())
}

/// Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the
/// identity matrix. Use it to test this property of your channel.
///
/// The partial trace `Tr_out J` over the output, in `out[..d_in * d_in]` (row-major).
///
/// # Usage
///
/// Use to inspect trace preservation: an unnormalized channel Choi matrix gives `I`.
/// Use [`choi_from_kraus`] to construct that matrix from Kraus operators.
/// `d_in`, `d_out` are in `1..=MAX_DIM`, with product at most `MAX_DIM`.
/// `j` has exactly `(d_in * d_out)^2` finite entries in row-major, input-first order.
/// `out` needs at least `d_in * d_in` entries; its unused tail is unchanged.
/// Every entry is read; Hermiticity is not required. This traces the output, not the input.
/// A trace-one Choi state gives `I / d_in`, not `I`; all entries are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d_in"` when `d_in` is outside `1..=MAX_DIM`; `"d_out"` when
/// `d_out` is outside that range or `d_in * d_out > MAX_DIM`; `"j"` when its length is not
/// `(d_in d_out)^2` or an entry is not finite; `"out"` when it is shorter than `d_in * d_in`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::choi_output_trace;
/// use ricemath_diamond::Complex;
/// let id = [
///     Complex::<f64>::one(), Complex::zero(),
///     Complex::zero(), Complex::one(),
/// ];
/// let mut j = [Complex::zero(); 16];
/// ricemath_diamond::choi_of_unitary(2, &id, &mut j).unwrap();
/// let mut out = [Complex::zero(); 4];
/// choi_output_trace(2, 2, &j, &mut out).unwrap();
/// assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[3].re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1].re.to_bits(), 0.0_f64.to_bits());
/// assert_eq!(out[2].im.to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Build the Choi matrix first with [`choi_from_kraus`] or [`choi_of_unitary`]. The method is the
/// [partial trace](https://en.wikipedia.org/wiki/Partial_trace) over the output.
///
/// # See also
///
/// - [`choi_from_kraus`]: constructs a Choi matrix.
/// - [`choi_of_unitary`]: constructs a unitary Choi matrix.
///
/// # References
///
/// - Method: `docs/methods/choi.md#choi_output_trace`.
/// - Watrous (2018) The Theory of Quantum Information; role: see-also; locator: missing; not read.
pub fn choi_output_trace<T: Float>(
    d_in: usize,
    d_out: usize,
    j: &[Complex<T>],
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let big = check_map_dims(d_in, d_out)?;
    check_values("j", j, big * big)?;
    check_room("out", out.len(), d_in * d_in)?;
    for i in 0..d_in {
        for k in 0..d_in {
            set(out, i * d_in + k, trace_entry(j, d_in, d_out, i, k));
        }
    }
    Ok(())
}
