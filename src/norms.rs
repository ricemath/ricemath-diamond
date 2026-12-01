//! The trace norm and the operator norm of a Hermitian matrix, and the Helstrom success
//! probability of telling two states apart.
//!
//! Status: planned. Row `TRACE-AND-OPERATOR-NORMS` writes this module and its test file
//! `tests/norms.rs`, and sets `status: implemented` in `spec/norms.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn trace_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
//! pub fn operator_norm<T: Float>(d: usize, a: &[Complex<T>]) -> Result<T, Error>
//! pub fn helstrom_success<T: Float>(d: usize, prior: T, rho: &[Complex<T>], sigma: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning: `||A||_1 = sum_k |lambda_k|`, `||A||_op = max_k |lambda_k|` for the eigenvalues of
//! the Hermitian `A`; `P = (1 + ||w rho - (1 - w) sigma||_1) / 2` is the best probability to
//! name the right state when `rho` comes with the prior `w` and `sigma` with `1 - w`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d` in
//! `1..=MAX_DIM` (`check_dim`, `"d"`); `a`, `rho`, `sigma` Hermitian with `d * d` finite entries
//! (`check_hermitian`, with their names; the states are not checked for trace or sign); `prior`
//! finite in `[0, 1]` (else `invalid("prior", ..)`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! lambda = crate::eigen::eigen_lower(d, a, values, None, work)   (ascending)
//! trace_norm:       s = sum_k |lambda_k|  (k ascending, one term after the other)
//! operator_norm:    max(|lambda_0|, |lambda_{d-1}|)
//! helstrom_success: m_ij = herm_at(rho, d, i, j).scale(w) - herm_at(sigma, d, i, j).scale(1 - w)
//!                   for all i, j; t = trace norm of m (as above); result min(1, (1 + t) * 0.5)
//! ```
