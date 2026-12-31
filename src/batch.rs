//! Batch functions: slices in, slices out, the same bits as the scalar function for each lane.
//!
//! Each `<name>_batch` takes the shared arguments, the lane slices `p` and `q`, and an output
//! slice of the same length. Lane `i` of `out` is the result of the scalar function on lane `i`
//! of the inputs: a value with the same bits, or the same [`Error`]. A wrong slice length gives
//! a [`BatchError`] and writes nothing. No function allocates.

mod kernel;

pub use kernel::batch_kernel;
#[cfg(feature = "simd")]
pub use kernel::force_scalar_kernel;

use crate::{Error, Float, discrim, pauli};

/// A wrong slice length in a batch call.
///
/// Units, range and layout: no units; the two lengths are counts of lanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices `p`, `q` and `out` have different lengths.
    LengthMismatch {
        /// The length of `p`.
        p: usize,
        /// The length of `q`.
        q: usize,
        /// The length of `out`.
        out: usize,
    },
}

fn check<T>(p: &[T], q: &[T], out: &[Result<T, Error>]) -> Result<(), BatchError> {
    if p.len() == q.len() && p.len() == out.len() {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            p: p.len(),
            q: q.len(),
            out: out.len(),
        })
    }
}

/// Computes the distance of many pairs of depolarizing channels in one call. Use it when you have a
/// list of weight pairs and one dimension `d`.
///
/// [`pauli::depolarizing_diamond`] for many lanes `(p[i], q[i])` with one dimension `d`.
///
/// # Usage
///
/// `out` must have the length of `p` and `q`. The result has the units of the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `p`, `q` and `out` differ in length; `out` is not
/// written. A bad lane gives the scalar [`Error`] in `out[i]`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{depolarizing_diamond, batch::depolarizing_diamond_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// depolarizing_diamond_batch(2, &[0.0, 0.5], &[1.0, 0.5], &mut out).unwrap();
/// assert_eq!(out[0].unwrap().to_bits(), depolarizing_diamond(2, 0.0_f64, 1.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// Each lane gives the same bits as [`crate::depolarizing_diamond`] on its own. Use that function
/// for one pair. See the [quantum depolarizing
/// channel](https://en.wikipedia.org/wiki/Quantum_depolarizing_channel).
///
/// # See also
///
/// - [`pauli::depolarizing_diamond`]: the scalar function.
pub fn depolarizing_diamond_batch<T: Float>(
    d: usize,
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(p, q, out)?;
    let f = |a, b| pauli::depolarizing_diamond(d, a, b);
    #[cfg(feature = "simd")]
    if crate::simd::pauli(d.saturating_mul(d), p, q, out, &f) {
        return Ok(());
    }
    kernel::run(p, q, out, f);
    Ok(())
}

/// Computes the distance of many pairs of dephasing channels in one call. Use it when you have a
/// list of weight pairs and one dimension `d`.
///
/// [`pauli::dephasing_diamond`] for many lanes `(p[i], q[i])` with one dimension `d`.
///
/// # Usage
///
/// `out` must have the length of `p` and `q`. The result has the units of the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `p`, `q` and `out` differ in length; `out` is not
/// written. A bad lane gives the scalar [`Error`] in `out[i]`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::{pauli::dephasing_diamond, batch::dephasing_diamond_batch};
/// let mut out = [Ok(0.0_f64); 1];
/// dephasing_diamond_batch(2, &[0.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0].unwrap().to_bits(), dephasing_diamond(2, 0.0_f64, 1.0).unwrap().to_bits());
/// ```
///
/// # How it fits
///
/// Each lane gives the same bits as [`crate::pauli::dephasing_diamond`] on its own. Use that
/// function for one pair. See [dephasing](https://en.wikipedia.org/wiki/Dephasing).
///
/// # See also
///
/// - [`pauli::dephasing_diamond`]: the scalar function.
pub fn dephasing_diamond_batch<T: Float>(
    d: usize,
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(p, q, out)?;
    let f = |a, b| pauli::dephasing_diamond(d, a, b);
    #[cfg(feature = "simd")]
    if crate::simd::pauli(d, p, q, out, &f) {
        return Ok(());
    }
    kernel::run(p, q, out, f);
    Ok(())
}

/// Computes the best chance to tell two depolarizing channels apart for many pairs of weights in
/// one call, with one prior and one dimension `d`.
///
/// [`discrim::depolarizing_discrimination`] for many lanes `(p[i], q[i])` with one `prior`
/// and one dimension `d`.
///
/// # Usage
///
/// `out` must have the length of `p` and `q`. The result is a probability for each lane.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `p`, `q` and `out` differ in length; `out` is not
/// written. A bad lane gives the scalar [`Error`] in `out[i]`.
///
/// # Examples
///
/// ```
/// use ricemath_diamond::batch::depolarizing_discrimination_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// depolarizing_discrimination_batch(0.5, 2, &[0.5], &[0.5], &mut out).unwrap();
/// assert_eq!(out[0].unwrap().to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Each lane gives the same bits as [`crate::discrim::depolarizing_discrimination`] on its own.
/// [`depolarizing_diamond_batch`] gives the distances for the same lanes. See [quantum state
/// discrimination](https://en.wikipedia.org/wiki/Quantum_state_discrimination).
///
/// # See also
///
/// - [`discrim::depolarizing_discrimination`]: the scalar function.
pub fn depolarizing_discrimination_batch<T: Float>(
    prior: T,
    d: usize,
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(p, q, out)?;
    let f = |a, b| discrim::depolarizing_discrimination(prior, d, a, b);
    #[cfg(feature = "simd")]
    if crate::simd::discrim(prior, d, p, q, out, &f) {
        return Ok(());
    }
    kernel::run(p, q, out, f);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
