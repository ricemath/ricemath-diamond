//! Lane kernels of the batch functions. Each lane runs the scalar function, so the bits match.

use crate::{Error, Float};

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use: `"avx2"` when the feature `simd` is on, the processor has AVX2
/// and the scalar kernel is not forced; `"neon"` on ARM64 with that feature; else `"scalar"`.
///
/// # Usage
///
/// Call it to see which lane kernel runs.
///
/// # Examples
///
/// ```
/// let name = ricemath_diamond::batch::batch_kernel();
/// assert!(name == "scalar" || name == "avx2" || name == "neon");
/// ```
///
/// # See also
///
/// - [`super::depolarizing_diamond_batch`]: a batch function.
///
/// # References
///
/// - Method: `docs/methods/kernel.md#batch_kernel`.
/// - No outside source: the method is a definition or is derived in this repository.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::avx2() {
        return "avx2";
    }
    #[cfg(feature = "simd")]
    if crate::simd::neon() {
        return "neon";
    }
    "scalar"
}

/// Forces the scalar kernel (`true`) or lets the processor decide (`false`). A test hook.
///
/// # Usage
///
/// Call it to compare the scalar kernel with the SIMD kernel. The setting is global.
///
/// # Examples
///
/// ```
/// ricemath_diamond::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_diamond::batch::batch_kernel(), "scalar");
/// ricemath_diamond::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// - [`batch_kernel`]: the name of the kernel in use.
///
/// # References
///
/// - Method: `docs/methods/kernel.md#force_scalar_kernel`.
/// - No outside source: the method is a definition or is derived in this repository.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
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
