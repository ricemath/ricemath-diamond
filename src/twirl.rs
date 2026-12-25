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
use crate::matrix::{get, get_real, herm_at, set, set_real};
use crate::types::MAX_DIM;

/// Turns a channel into the Pauli channel that has the same average error. Use it to get the chance
/// of each Pauli error from a Choi matrix.
///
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
/// # How it fits
///
/// Pass two such lists to [`crate::pauli_channel_diamond`] to compare two twirled channels.
/// [`average_gate_fidelity`] gives one summary number instead. Build the Choi matrix with
/// [`crate::choi_from_kraus`] or [`crate::choi_of_unitary`]. See the [Pauli
/// group](https://en.wikipedia.org/wiki/Pauli_group).
///
/// # See also
///
/// - [`crate::pauli_channel_diamond`]: distance between two Pauli probability lists.
/// - [`crate::average_gate_fidelity`]: average channel fidelity against the identity.
/// - [`crate::choi_from_kraus`]: construct the input Choi matrix from Kraus operators.
///
/// # References
///
/// - Method: `docs/methods/twirl.md#pauli_twirl`.
/// - Nielsen et al. (2000) Quantum Computation and Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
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

/// Tells you how close a channel is to doing nothing, on average over all input states. A result of
/// 1 means a perfect "do nothing". Use it as one summary number of a gate.
///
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
/// # How it fits
///
/// [`pauli_twirl`] gives the chance of each Pauli error. [`crate::diamond_distance_bounds`] bounds
/// the worst-case distance of two channels. Build the Choi matrix with [`crate::choi_of_unitary`]
/// or [`crate::choi_from_kraus`]. See [fidelity of quantum
/// states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`crate::pauli_twirl`]: individual Pauli error probabilities after twirling.
/// - [`crate::choi_of_unitary`]: construct a unitary channel's Choi matrix.
/// - [`crate::diamond_distance_bounds`]: bound the worst-case distance of two channels.
///
/// # References
///
/// - Method: `docs/methods/twirl.md#average_gate_fidelity`.
/// - Nielsen et al. (2000) Quantum Computation and Quantum Information; role: formula; locator: missing; not read.
/// - Open gap: the cited work was not read, so there is no locator.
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

/// Gives the full Pauli transfer matrix of a one- or two-qubit channel: how the channel changes
/// each Pauli operation. Use it to see the channel in detail.
///
/// Pauli transfer matrix `R` of a channel on `n` qubits, `R[p 4^n + q] = re Tr(P_p Phi(P_q)) / d`.
///
/// # Usage
///
/// Use for the full Pauli transfer matrix of a one- or two-qubit channel; the diagonal of `R`
/// is what [`pauli_twirl`] keeps. `n` is the qubit count in `1..=2`, `d = 2^n`. `j` is a
/// row-major Hermitian Choi matrix with `d^4` finite entries in the convention of the module
/// `choi` (input first, trace `d` for a channel). `out` needs at least `16^n` entries and
/// receives `R` row-major, rows `p` and columns `q` in the base-4 `I, X, Y, Z` order, first
/// qubit most significant; later entries stay unchanged. Complete positivity and trace
/// preservation are assumed, not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `n` outside `1..=2`, `j` for a length other than `d^4`, a
/// nonfinite entry or failure of the Hermitian check, or `out` if shorter than `16^n`. Checks
/// run in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::twirl::pauli_transfer_matrix;
/// use ricemath_diamond::{choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let mut j = [zero; 16];
/// choi_of_unitary(2, &[one, zero, zero, one], &mut j).unwrap();
/// let mut r = [0.0_f64; 16];
/// pauli_transfer_matrix(1, &j, &mut r).unwrap();
/// // The identity channel has the identity as its transfer matrix.
/// assert_eq!(r[0].to_bits(), 1.0_f64.to_bits());
/// assert_eq!(r[5].to_bits(), 1.0_f64.to_bits());
/// assert_eq!(r[1].to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`pauli_twirl`] keeps only the diagonal of this matrix. [`unitarity`] and [`process_fidelity`]
/// use the same Choi matrix. See [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices).
///
/// # See also
///
/// - [`pauli_twirl`]: the diagonal of `R` as error probabilities.
/// - [`unitarity`]: the unitarity from the same matrix.
/// - [`process_fidelity`]: the process fidelity against the identity.
///
/// # References
///
/// - Method: `docs/methods/twirl.md#pauli_transfer_matrix`.
/// - No outside source: the method is a definition or is derived in this repository.
pub fn pauli_transfer_matrix<T: Float>(
    n: usize,
    j: &[Complex<T>],
    out: &mut [T],
) -> Result<(), Error> {
    if !(1..=2).contains(&n) {
        return Err(invalid("n", "must be in 1 ..= 2"));
    }
    let d = 1_usize << n;
    let dim = d * d;
    check_hermitian("j", dim, j)?;
    check_room("out", out.len(), dim * dim)?;
    fill_ptm(n, j, out);
    Ok(())
}

/// Tells you how close a channel is to doing nothing, in the process (entanglement) form. A result
/// of 1 means a perfect "do nothing". Use it when a formula asks for this form.
///
/// Process fidelity `F_pro = sum_ij re J[(i d + i), (j d + j)] / d^2` of a channel against the identity.
///
/// # Usage
///
/// Use for the process (entanglement) fidelity; [`crate::average_gate_fidelity`] is
/// `(d F_pro + 1) / (d + 1)`. `d` is the dimension in `1..=4`, not the qubit count. `j` is a
/// row-major Hermitian Choi matrix with `d^4` finite entries, unnormalized (trace `d` for a
/// channel). The result is dimensionless. Trace preservation is assumed, not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `d` outside `1..=4`, or `j` for a length other than `d^4`, a
/// nonfinite entry or failure of the Hermitian check. Checks run in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::twirl::process_fidelity;
/// use ricemath_diamond::{choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let mut j = [zero; 16];
/// choi_of_unitary(2, &[one, zero, zero, one], &mut j).unwrap();
/// assert_eq!(process_fidelity(2, &j).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`average_gate_fidelity`] is `(d F + 1) / (d + 1)` of this number. [`pauli_transfer_matrix`]
/// gives the full matrix. See [fidelity of quantum
/// states](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`crate::average_gate_fidelity`]: the average gate fidelity.
/// - [`pauli_transfer_matrix`]: the full transfer matrix.
/// - [`unitarity`]: the unitarity of the channel.
///
/// # References
///
/// - Method: `docs/methods/twirl.md#process_fidelity`.
/// - No outside source: the method is a definition or is derived in this repository.
pub fn process_fidelity<T: Float>(d: usize, j: &[Complex<T>]) -> Result<T, Error> {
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
    Ok(s / T::from_usize(dim))
}

/// Tells you how unitary a one- or two-qubit channel is, as a number up to 1. A perfect gate gives
/// 1, and noise lowers it. Use it to see how much a channel mixes states.
///
/// Unitarity `sum_{p,q >= 1} R_pq^2 / (d^2 - 1)` of a channel on `n` qubits.
///
/// # Usage
///
/// Use to measure how unitary a trace-preserving channel is: `1` for a unitary channel,
/// `(1 - p)^2` for depolarizing noise of strength `p`. `n` is the qubit count in `1..=2`.
/// `j` is a row-major Hermitian Choi matrix with `d^4` finite entries, unnormalized (trace
/// `d`). The formula holds for a trace-preserving channel, which is not checked. The result
/// is dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `n` outside `1..=2`, or `j` for a length other than `d^4`, a
/// nonfinite entry or failure of the Hermitian check. Checks run in that order.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::twirl::unitarity;
/// use ricemath_diamond::{choi_of_unitary, Complex};
/// let (one, zero) = (Complex::<f64>::one(), Complex::zero());
/// let mut j = [zero; 16];
/// choi_of_unitary(2, &[one, zero, zero, one], &mut j).unwrap();
/// assert_eq!(unitarity(1, &j).unwrap().to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// It sums the squares of the Pauli transfer matrix from [`pauli_transfer_matrix`].
/// [`process_fidelity`] and [`average_gate_fidelity`] measure closeness to doing nothing. See
/// [Pauli matrices](https://en.wikipedia.org/wiki/Pauli_matrices).
///
/// # See also
///
/// - [`pauli_transfer_matrix`]: the matrix the sum runs over.
/// - [`process_fidelity`]: the process fidelity against the identity.
/// - [`pauli_twirl`]: the Pauli error probabilities.
///
/// # References
///
/// - Method: `docs/methods/twirl.md#unitarity`.
/// - Wallman (2015) unitarity of a channel; role: see-also; locator: missing; not read.
pub fn unitarity<T: Float>(n: usize, j: &[Complex<T>]) -> Result<T, Error> {
    if !(1..=2).contains(&n) {
        return Err(invalid("n", "must be in 1 ..= 2"));
    }
    let d = 1_usize << n;
    let dim = d * d;
    check_hermitian("j", dim, j)?;
    let mut r = [T::ZERO; 256];
    fill_ptm(n, j, &mut r);
    let mut s = T::ZERO;
    for p in 1..dim {
        for q in 1..dim {
            let v = get_real(&r, p * dim + q);
            s = s + v * v;
        }
    }
    Ok(s / T::from_usize(dim - 1))
}

/// `R[p 4^n + q] = re sum_ijab P_q[i][j] P_p[b][a] J[(i d + a), (j d + b)] / d` (inputs checked).
fn fill_ptm<T: Float>(n: usize, j: &[Complex<T>], out: &mut [T]) {
    let d = 1_usize << n;
    let dim = d * d;
    for p in 0..dim {
        for q in 0..dim {
            let mut s = Complex::<T>::zero();
            for i in 0..d {
                for c in 0..d {
                    let pq: Complex<T> = pauli_at(n, q, i, c);
                    for a in 0..d {
                        for b in 0..d {
                            let pp: Complex<T> = pauli_at(n, p, b, a);
                            s = s + pq * pp * herm_at(j, dim, i * d + a, c * d + b);
                        }
                    }
                }
            }
            set_real(out, p * dim + q, s.re / T::from_usize(d));
        }
    }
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
