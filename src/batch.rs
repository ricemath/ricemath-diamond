//! Batch functions: slices in, slices out, the same bits as the scalar function for each lane.
//!
//! Each `<name>_batch` takes the shared arguments, the lane slices `p` and `q`, and an output
//! slice of the same length. Lane `i` of `out` is the result of the scalar function on lane `i`
//! of the inputs: a value with the same bits, or the same [`Error`]. A wrong slice length gives
//! a [`BatchError`] and writes nothing. No function allocates.

mod kernel;

use kernel::Lane;
pub use kernel::batch_kernel;
#[doc(hidden)]
pub use kernel::force_scalar_kernel;

use crate::error::check_dim;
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
    let lane = check_dim("d", d).ok().map(|()| {
        let f = T::from_usize(d * d);
        Lane::Diamond((f - T::ONE) / f)
    });
    kernel::run(p, q, out, |a, b| pauli::depolarizing_diamond(d, a, b), lane);
    Ok(())
}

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
    let lane = check_dim("d", d).ok().map(|()| {
        let f = T::from_usize(d);
        Lane::Diamond((f - T::ONE) / f)
    });
    kernel::run(p, q, out, |a, b| pauli::dephasing_diamond(d, a, b), lane);
    Ok(())
}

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
    let lane = check_dim("d", d)
        .ok()
        .map(|()| Lane::Discr(prior, T::from_usize(d * d)));
    kernel::run(
        p,
        q,
        out,
        |a, b| discrim::depolarizing_discrimination(prior, d, a, b),
        lane,
    );
    Ok(())
}
