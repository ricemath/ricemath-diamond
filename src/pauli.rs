//! The diamond-norm distances of Pauli-diagonal maps: Pauli channels, qubit channels given by
//! the diagonal of their Pauli transfer matrix, and depolarizing channels. All exact.
//!
//! Status: planned. Row `PAULI-DIAGONAL-CHANNELS` writes this module and its test file
//! `tests/pauli.rs`, and sets `status: implemented` in `spec/pauli.yaml`. Nothing else is
//! in this file yet.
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
