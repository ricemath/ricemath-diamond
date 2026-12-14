//! Lane kernels of the batch functions. Each lane runs the scalar function, so the bits match.

use crate::{Error, Float};

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use: always the scalar one in this build.
///
/// # Usage
///
/// Call it to see which lane kernel runs.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_diamond::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`super::depolarizing_diamond_batch`]: a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Runs `f` on each lane pair, in chunks of at most [`CHUNK`] lanes. The caller checked the lengths.
pub(crate) fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    f: F,
) {
    for ((pc, qc), oc) in p
        .chunks(CHUNK)
        .zip(q.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        for ((&a, &b), o) in pc.iter().zip(qc).zip(oc) {
            *o = f(a, b);
        }
    }
}
