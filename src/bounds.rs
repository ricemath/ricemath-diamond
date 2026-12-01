//! Two-sided bounds of the diamond norm of a Hermiticity-preserving map from its Choi matrix,
//! and of the diamond distance of two channels.
//!
//! Status: planned. Row `CHOI-DIAMOND-BOUNDS` writes this module and its test file
//! `tests/bounds.rs`, and sets `status: implemented` in `spec/bounds.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn diamond_bounds<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>]) -> Result<DiamondBounds<T>, Error>
//! pub fn diamond_distance_bounds<T: Float>(d_in: usize, d_out: usize, j1: &[Complex<T>], j2: &[Complex<T>]) -> Result<DiamondBounds<T>, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Bounds"): for the Hermitian Choi matrix `J` (convention of the
//! module `choi`) of a map `Phi`, `||J||_1 / d_in <= ||Phi||_diamond <= lambda_max(Tr_out |J|)`.
//! The lower bound is the maximally entangled input; the upper bound is the feasible point
//! `Y_0 = Y_1 = |J|` of the dual semidefinite program. When the two values meet, they give the
//! norm (for example every Pauli-diagonal map, every map with `d_in = 1`). The distance of two
//! channels uses `J = J1 - J2`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d_in` in `1..=MAX_DIM` (`check_dim`, `"d_in"`); `d_out` in `1..=MAX_DIM`
//! (`check_dim`, `"d_out"`); `d_in * d_out <= MAX_DIM` (else `invalid("d_out", ..)`);
//! `j`, `j1`, `j2` Hermitian with `D * D` finite entries, `D = d_in d_out` (`check_hermitian`,
//! with their names).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! m = the Hermitian view of j (herm_at); for the distance m_xy = herm_at(j1) - herm_at(j2)
//! (lambda, V) = crate::eigen::eigen_lower(D, m, values, Some(vectors), work)  (ascending)
//! lower = (sum_k |lambda_k|, k ascending) / d_in
//! A_xy = sum_k (v_xk * conj(v_yk)).scale(|lambda_k|)   (k ascending; all x, y)
//! R_ik = sum_a A[(i d_out + a), (k d_out + a)]         (a ascending)
//! upper = max(lambda_max(R), lower), lambda_max = the last value of eigen_lower(d_in, R, ..)
//! ```
