//! The Pauli twirl of a one- or two-qubit channel (its Pauli error probabilities) and the
//! average gate fidelity of a channel against the identity, from the Choi matrix.
//!
//! Status: implemented (spec `spec/twirl.yaml`). Row `PAULI-TWIRL-AND-GATE-FIDELITY`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn pauli_twirl<T: Float>(n: usize, j: &[Complex<T>], out: &mut [T]) -> Result<(), Error>
//! pub fn average_gate_fidelity<T: Float>(d: usize, j: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning: twirling a channel over the Pauli group keeps the diagonal of its Pauli transfer
//! matrix and gives the Pauli channel with `p_P = <<P|J|P>> / d^2`, where `|P>>` has the entry
//! `P[a][i]` at `i d + a` (the Choi convention of the module `choi`; `d = 2^n`). The process
//! fidelity is `F_pro = <<I|J|I>> / d^2 = sum_ij re J[(i d + i), (j d + j)] / d^2`, and the average
//! gate fidelity of a trace-preserving channel is `(d F_pro + 1) / (d + 1)`. The diamond distance
//! of two twirled channels is the `pauli_channel_diamond` of their probabilities.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `n` in
//! `1..=2` (else `invalid("n", ..)`); `d` in `1..=4` (else `invalid("d", ..)`); `j` Hermitian
//! with `d^2 * d^2` finite entries (`check_hermitian`, `"j"`); `out` at least `4^n` entries
//! (`check_room`, `"out"`). Pauli string `m` (index order: one base-4 digit per qubit,
//! `I, X, Y, Z` = 0, 1, 2, 3, the first qubit most significant) goes to `out[m]`.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, herm_at, set_real}`, not indexing):
//!
//! ```text
//! D = d * d (d = 2^n for pauli_twirl)
//! pauli_twirl: for each string P: v_(i d + a) = P[a][i] (the Kronecker product of the qubit
//!   matrices, entries 0, 1, -1, i, -i exact); s = sum_x sum_y conj(v_x) * (herm_at(j, D, x, y)
//!   * v_y) (x outer, y inner, ascending); out[m] = s.re / d^2 (from_usize)
//! average_gate_fidelity: s = sum_i sum_k re herm_at(j, D, i d + i, k d + k) (i outer);
//!   f = s / d^2; result (d f + 1) / (d + 1)
//! ```

use crate::complex::Complex;
use crate::error::{Error, check_hermitian, check_room, invalid};
use crate::float::Float;
use crate::matrix::{get, herm_at, set, set_real};
use crate::types::MAX_DIM;

/// Pauli error probabilities `p_P = <<P|J|P>> / d^2` of the twirl of a channel on `n` qubits.
///
/// # Usage
///
/// Use for Pauli error probabilities after twirling; use [`crate::average_gate_fidelity`]
/// for average fidelity against the identity. `n` is a qubit count in `1..=2`, `d = 2^n`.
/// Supply a row-major Hermitian Choi matrix `j` with `d^4` finite entries, input first:
/// `|P>>` has entry `P[a][i]` at `i d + a`. Use the unnormalized Choi convention (trace `d`
/// for a channel), rather than a density matrix of trace 1. Complete positivity and trace
/// preservation are assumed for probabilities, not checked. `out` needs at least `4^n`
/// entries; later entries stay unchanged. Output order is base-4 `I, X, Y, Z` per qubit,
/// first qubit most significant; the probabilities are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `n` outside `1..=2`, `j` for a length other than `d^4`,
/// a nonfinite entry or failure of the Hermitian check, or `out` if shorter than `4^n`.
/// Checks run in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{pauli_twirl, choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let identity = [one, zero, zero, one];
/// let mut j = [zero; 16];
/// choi_of_unitary(2, &identity, &mut j).unwrap();
/// let mut probabilities = [0.0_f64; 4];
/// pauli_twirl(1, &j, &mut probabilities).unwrap();
/// // An ideal gate has only the identity Pauli error.
/// assert_eq!(probabilities.map(f64::to_bits), [1.0_f64, 0.0, 0.0, 0.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// - [`crate::pauli_channel_diamond`]: distance between two Pauli probability lists.
/// - [`crate::average_gate_fidelity`]: average channel fidelity against the identity.
/// - [`crate::choi_from_kraus`]: construct the input Choi matrix from Kraus operators.
pub fn pauli_twirl<T: Float>(n: usize, j: &[Complex<T>], out: &mut [T]) -> Result<(), Error> {
    if !(1..=2).contains(&n) {
        return Err(invalid("n", "must be in 1 ..= 2"));
    }
    let d = 1_usize << n;
    let dim = d * d;
    check_hermitian("j", dim, j)?;
    check_room("out", out.len(), dim)?;
    for m in 0..dim {
        let mut v = [Complex::<T>::zero(); MAX_DIM];
        fill_pauli(n, m, d, &mut v);
        let s = bracket(&v, j, dim);
        set_real(out, m, s.re / T::from_usize(dim));
    }
    Ok(())
}

/// Average gate fidelity `(d F_pro + 1) / (d + 1)` of a channel against the identity.
///
/// # Usage
///
/// Use to summarize a trace-preserving channel's fidelity against the identity;
/// use [`crate::pauli_twirl`] when the individual Pauli error probabilities are needed.
/// `d` is the system dimension in `1..=4`, not the qubit count. `j` is a row-major,
/// input-first Hermitian Choi matrix with `d^4` finite entries, using the unnormalized
/// convention (trace `d` for a channel). A trace-1 Choi state gives the wrong normalization.
/// `F_pro = sum_{i,k} re J[(i d + i), (k d + k)] / d^2`; the result is dimensionless.
/// Complete positivity and trace preservation are assumed for fidelity, not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `d` outside `1..=4`, or `j` for a length other than
/// `d^4`, a nonfinite entry or failure of the Hermitian check. Checks run in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{average_gate_fidelity, choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let identity = [one, zero, zero, one];
/// let mut j = [zero; 16];
/// choi_of_unitary(2, &identity, &mut j).unwrap();
/// let fidelity = average_gate_fidelity(2, &j).unwrap();
/// assert_eq!(fidelity.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`crate::pauli_twirl`]: individual Pauli error probabilities after twirling.
/// - [`crate::choi_of_unitary`]: construct a unitary channel's Choi matrix.
/// - [`crate::diamond_distance_bounds`]: bound the worst-case distance of two channels.
pub fn average_gate_fidelity<T: Float>(d: usize, j: &[Complex<T>]) -> Result<T, Error> {
    if !(1..=4).contains(&d) {
        return Err(invalid("d", "must be in 1 ..= 4"));
    }
    let dim = d * d;
    check_hermitian("j", dim, j)?;
    let mut s = T::ZERO;
    for i in 0..d {
        let row = i * d + i;
        for k in 0..d {
            s = s + herm_at(j, dim, row, k * d + k).re;
        }
    }
    let pro = s / T::from_usize(dim);
    let num = T::from_usize(d) * pro + T::ONE;
    let den = T::from_usize(d) + T::ONE;
    Ok(num / den)
}

/// `v[i * d + a] = P[a][i]` for Pauli string `m` (first qubit most significant).
fn fill_pauli<T: Float>(n: usize, m: usize, d: usize, v: &mut [Complex<T>]) {
    for i in 0..d {
        for a in 0..d {
            set(v, i * d + a, pauli_at(n, m, a, i));
        }
    }
}

/// Entry `(row, col)` of the Kronecker product of the qubit Paulis named by `m`.
fn pauli_at<T: Float>(n: usize, m: usize, row: usize, col: usize) -> Complex<T> {
    let mut prod = Complex::<T>::one();
    for q in 0..n {
        let shift = n - 1 - q;
        let kind = (m >> (shift * 2)) & 3;
        prod = prod * pauli_entry(kind, (row >> shift) & 1, (col >> shift) & 1);
    }
    prod
}

/// `P[row][col]` of one qubit Pauli `kind`: `I, X, Y, Z` = 0, 1, 2, 3.
fn pauli_entry<T: Float>(kind: usize, row: usize, col: usize) -> Complex<T> {
    let one = Complex::<T>::one();
    let imag = Complex::new(T::ZERO, T::ONE);
    match (kind, row, col) {
        (0 | 3, 0, 0) | (0, 1, 1) | (1, 0, 1) | (1, 1, 0) => one,
        (2, 0, 1) => -imag,
        (2, 1, 0) => imag,
        (3, 1, 1) => -one,
        _ => Complex::zero(),
    }
}

/// `sum_x sum_y conj(v_x) * (J_xy * v_y)`, with `x` outer and `y` inner.
fn bracket<T: Float>(v: &[Complex<T>], j: &[Complex<T>], dim: usize) -> Complex<T> {
    let mut s = Complex::<T>::zero();
    for x in 0..dim {
        let left = get(v, x).conj();
        for y in 0..dim {
            let right = herm_at(j, dim, x, y) * get(v, y);
            s = s + left * right;
        }
    }
    s
}
