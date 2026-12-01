//! The Pauli twirl of a one- or two-qubit channel (its Pauli error probabilities) and the
//! average gate fidelity of a channel against the identity, from the Choi matrix.
//!
//! Status: planned. Row `PAULI-TWIRL-AND-GATE-FIDELITY` writes this module and its test file
//! `tests/twirl.rs`, and sets `status: implemented` in `spec/twirl.yaml`. Nothing else is
//! in this file yet.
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
