//! Choi matrices: of a map in Kraus form, of a unitary channel, and the partial trace over the
//! output (the trace-preservation check `Tr_out J = I`).
//!
//! Status: planned. Row `CHOI-MATRICES` writes this module and its test file
//! `tests/choi.rs`, and sets `status: implemented` in `spec/choi.yaml`. Nothing else is
//! in this file yet.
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
