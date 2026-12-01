//! The best success probability to tell two unitary channels apart, with a prior, from the
//! eigenphases of `U^dagger V` or from two qubit unitaries. Exact.
//!
//! Status: planned. Row `UNITARY-DISCRIMINATION` writes this module and its test file
//! `tests/discrim.rs`, and sets `status: implemented` in `spec/discrim.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn unitary_discrimination_from_phases<T: Float>(prior: T, phases: &[T]) -> Result<T, Error>
//! pub fn unitary_discrimination_qubit<T: Float>(prior: T, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Meaning (`PLAN.md`, section "Unitary channels"): with the prior `w` for `U` and `1 - w` for
//! `V`, the best success probability is `P = (1 + ||w U.U^dagger - (1 - w) V.V^dagger||_diamond)
//! / 2`, and `||w U.U^dagger - (1 - w) V.V^dagger||_diamond = sqrt((1 - 2 w)^2 + 4 w (1 - w)
//! s^2)` with `s = sqrt(1 - delta^2)` of the module `unitary` (`s = sin(a / 2)`, or 1). The form
//! `sqrt(1 - 4 w (1 - w) delta^2)` cancels when `delta` is near 1: the fixture rows of the case
//! `tiny` reject it.
//!
//! Inputs, checked first in the order of the arguments: `prior` finite in `[0, 1]` (else
//! `invalid("prior", ..)`); `phases` by `crate::unitary::check_phases` (`"phases"`); `u` and `v`
//! by `crate::error::check_unitary` with `d = 2` (`"u"`, `"v"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`):
//!
//! ```text
//! s = crate::unitary::half_arc_sine(phases)   or   crate::unitary::qubit_half_gap(u, v)
//! q = 1 - w; g = w - q; t = (w * q) * (s * s)
//! result = min(1, (1 + sqrt(g * g + t * 4)) * 0.5)
//! ```
