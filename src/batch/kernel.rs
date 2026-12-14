//! Lane kernels of the batch functions. Each lane runs the scalar function, so the bits match.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::{Error, Float};

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics and slice casts; each unsafe block has a SAFETY comment"
)]
#[path = "../simd/x86_64.rs"]
mod avx2;

/// The stand-in when no SIMD kernel is compiled: it writes no lane.
#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
mod avx2 {
    use super::{Float, Lane};

    pub(super) fn available() -> bool {
        false
    }

    pub(super) fn compute<T: Float>(_: Lane<T>, _: &[T], _: &[T], _: &mut [T]) -> usize {
        0
    }
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// The shared arguments of a lane kernel, for the whole vectors of a chunk.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Lane<T> {
    /// `(g + g) * k` with `g = |p - q|`; a lane needs finite `p` and `q`.
    Diamond(T),
    /// The depolarizing discrimination with `prior` and `f = d * d`; a lane needs `p` and `q`
    /// finite and in `[0, 1]`.
    Discr(T, T),
}

impl<T: Float> Lane<T> {
    fn valid(self, a: T, b: T) -> bool {
        let finite = a.is_finite() && b.is_finite();
        match self {
            Self::Diamond(_) => finite,
            Self::Discr(..) => finite && a >= T::ZERO && a <= T::ONE && b >= T::ZERO && b <= T::ONE,
        }
    }
}

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`). A test hook:
/// the results have the same bits with both kernels.
///
/// # Usage
///
/// Call it with `true` before a batch call to run the scalar kernel, and with `false` to undo.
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
#[doc(hidden)]
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.store(force, Ordering::Relaxed);
}

fn use_simd() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && avx2::available()
}

/// The most lanes that one chunk holds.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use: `"avx2"` with the feature `simd` on a processor with AVX2
/// (and not forced to scalar), else `"scalar"`.
///
/// # Usage
///
/// Call it to see which lane kernel runs.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_diamond::batch::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`super::depolarizing_diamond_batch`]: a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    if use_simd() { "avx2" } else { "scalar" }
}

/// Runs `f` on each lane pair, in chunks of at most [`CHUNK`] lanes. The caller checked the lengths.
/// With `lane` and a SIMD kernel, the whole vectors of valid lanes run in SIMD; the others run `f`.
pub(crate) fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    f: F,
    lane: Option<Lane<T>>,
) {
    // A probe lane: an error here means a bad shared argument, so every lane runs `f`.
    let lane = lane.filter(|_| use_simd() && f(T::ZERO, T::ZERO).is_ok());
    for ((pc, qc), oc) in p
        .chunks(CHUNK)
        .zip(q.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        let mut buf = [T::ZERO; CHUNK];
        let done = match (lane, buf.get_mut(..pc.len())) {
            (Some(l), Some(b)) => avx2::compute(l, pc, qc, b),
            _ => 0,
        };
        for (i, ((&a, &b), o)) in pc.iter().zip(qc).zip(oc).enumerate() {
            let simd = lane.filter(|l| i < done && l.valid(a, b));
            *o = match (simd, buf.get(i)) {
                (Some(_), Some(&v)) => Ok(v),
                _ => f(a, b),
            };
        }
    }
}
