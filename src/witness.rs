//! Lower bounds of the diamond norm from a stated input: a reference state `sigma` (an
//! entangled input) or a pure product input `|phi>`.
//!
//! Status: planned. Row `INPUT-STATE-LOWER-BOUNDS` writes this module and its test file
//! `tests/witness.rs`, and sets `status: implemented` in `spec/witness.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn diamond_lower_at<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>], sigma: &[Complex<T>]) -> Result<T, Error>
//! pub fn diamond_lower_product<T: Float>(d_in: usize, d_out: usize, j: &[Complex<T>], ket: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Bounds"): every pure input of the input and a reference system is
//! `(sqrt(sigma) x I) |Omega>` up to a unitary on the reference, so
//! `||(sqrt(sigma) x I) J (sqrt(sigma) x I)||_1 <= ||Phi||_diamond` for every state `sigma`, with
//! equality for the best one; `sigma = I / d_in` gives the lower bound of `diamond_bounds`. A
//! product input `|phi>` gives `||Phi(|phi><phi|)||_1` with
//! `Phi(|phi><phi|)_ab = sum_ij phi_i conj(phi_j) J[(i d_out + a), (j d_out + b)]`.
//!
//! Inputs, checked first in the order of the arguments (helpers of `crate::error`): `d_in` in `1..=MAX_DIM` (`check_dim`, `"d_in"`); `d_out` in `1..=MAX_DIM`
//! (`check_dim`, `"d_out"`); `d_in * d_out <= MAX_DIM` (else `invalid("d_out", ..)`);
//! `j` Hermitian with `D * D` finite entries, `D = d_in d_out` (`check_hermitian`, `"j"`);
//! `sigma` Hermitian `d_in x d_in` (`check_hermitian`, `"sigma"`), with
//! `|sum_i re sigma_ii - 1| <= crate::error::PHYSICAL_TOL` (else `invalid("sigma", ..)`) and no
//! eigenvalue below `-c` (`c = crate::eigen::cutoff`; else `invalid("sigma", ..)`); `ket`
//! exactly `d_in` finite entries with `|sum_i |phi_i|^2 - 1| <= PHYSICAL_TOL` (else
//! `invalid("ket", ..)`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::matrix::{get, set, herm_at, get_real}`, not indexing;
//! work matrices are stack arrays of `MAX_DIM * MAX_DIM` entries):
//!
//! ```text
//! diamond_lower_at:
//!   (lambda, V) = eigen_lower(d_in, sigma, ..); mu_k = sqrt(lambda_k) for lambda_k > c, else 0
//!   S_ij = sum_k (v_ik * conj(v_jk)).scale(mu_k)        (k ascending)
//!   T_(i a), y = sum_k S_ik * herm_at(j, D, k d_out + a, y)       (k ascending; all y)
//!   M_x, (k b) = sum_l T_x, (l d_out + b) * S_lk                  (l ascending)
//!   result = sum_k |lambda_k(M)| over eigen_lower(D, M, ..) (it reads the lower triangle of M)
//! diamond_lower_product:
//!   X_ab = sum_i sum_k (phi_i * conj(phi_k)) * herm_at(j, D, i d_out + a, k d_out + b)
//!          (i outer, k inner, both ascending)
//!   result = sum_k |lambda_k(X)| over eigen_lower(d_out, X, ..)
//! ```
