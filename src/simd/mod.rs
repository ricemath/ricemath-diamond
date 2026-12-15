//! SIMD lane kernels of the batch functions. The scalar functions are the definition: each lane
//! gets the bits of the scalar function. A lane that is not valid is left to the scalar function.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

use crate::{Error, Float};
use core::sync::atomic::{AtomicBool, Ordering};

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// The lane function that a SIMD kernel computes.
pub(crate) enum Op<T> {
    /// `(g + g) * k` with `g = |p - q|`; `k` is `(f - 1) / f`.
    Pauli { k: T },
    /// The depolarizing discrimination with this `prior` and `f = d^2`.
    Discrim { prior: T, f: T },
}

impl<T: Float> Op<T> {
    /// True when the lane `(a, b)` is valid, so that the vector code gives the scalar bits.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub(crate) fn valid(&self, a: T, b: T) -> bool {
        let unit = |v: T| v >= T::ZERO && v <= T::ONE;
        let finite = a.is_finite() && b.is_finite();
        match self {
            Self::Pauli { .. } => finite,
            Self::Discrim { .. } => finite && unit(a) && unit(b),
        }
    }
}

/// Forces the scalar kernel (`true`) or lets the processor decide (`false`).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the AVX2 kernels run: the processor has AVX2 and the scalar kernel is not forced.
pub(crate) fn avx2() -> bool {
    if FORCE_SCALAR.load(Ordering::Relaxed) {
        return false;
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(all(target_arch = "x86_64", not(feature = "std")))]
    {
        cfg!(target_feature = "avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// True when NEON kernels run. ARM64 always has NEON.
pub(crate) fn neon() -> bool {
    cfg!(target_arch = "aarch64") && !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// Runs the lane function `(g + g) * ((f - 1) / f)`; false when the scalar kernel is needed.
/// `scalar` is the scalar function and `size` is `f` as a count.
pub(crate) fn pauli<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    size: usize,
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    scalar: &F,
) -> bool {
    if scalar(T::ZERO, T::ZERO).is_err() {
        return false;
    }
    let f = T::from_usize(size);
    run(
        p,
        q,
        out,
        &Op::Pauli {
            k: (f - T::ONE) / f,
        },
        scalar,
    )
}

/// Runs the depolarizing discrimination lane function; false when the scalar kernel is needed.
pub(crate) fn discrim<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    prior: T,
    d: usize,
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    scalar: &F,
) -> bool {
    if scalar(T::ZERO, T::ZERO).is_err() {
        return false;
    }
    let f = T::from_usize(d * d);
    run(p, q, out, &Op::Discrim { prior, f }, scalar)
}

#[cfg(target_arch = "x86_64")]
fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    op: &Op<T>,
    scalar: &F,
) -> bool {
    if !avx2() {
        return false;
    }
    x86_64::run(p, q, out, op, scalar);
    true
}

#[cfg(target_arch = "aarch64")]
fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    op: &Op<T>,
    scalar: &F,
) -> bool {
    if !neon() {
        return false;
    }
    aarch64::run(p, q, out, op, scalar);
    true
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    _p: &[T],
    _q: &[T],
    _out: &mut [Result<T, Error>],
    _op: &Op<T>,
    _scalar: &F,
) -> bool {
    false
}
