//! NEON kernels: 2 lanes of f64 or 4 lanes of f32. Each lane does the operations of the scalar
//! code in the same order: no fused multiply-add, no reordered sum.

use super::Op;
use crate::{Error, Float};

/// Makes the kernels of one lane type. NEON is present on every ARM64 target.
macro_rules! kernels {
    ($m:ident, $ty:ty, $n:literal, $load:ident, $set1:ident, $sub:ident,
     $add:ident, $mul:ident, $div:ident, $abs:ident, $min:ident, $store:ident, $reg:ident) => {
        mod $m {
            use core::arch::aarch64::{
                $abs, $add, $div, $load, $min, $mul, $reg, $set1, $store, $sub,
            };

            #[target_feature(enable = "neon")]
            fn load(a: &[$ty; $n]) -> $reg {
                // SAFETY: `a` holds a full register; the load needs no alignment.
                unsafe { $load(a.as_ptr()) }
            }

            #[target_feature(enable = "neon")]
            fn abs(x: $reg) -> $reg {
                $abs(x)
            }

            #[target_feature(enable = "neon")]
            fn save(v: $reg) -> [$ty; $n] {
                let mut out = [0.0; $n];
                // SAFETY: `out` has room for a whole register and the store needs no alignment.
                unsafe { $store(out.as_mut_ptr(), v) };
                out
            }

            /// `w * ((1 - x) + x / f)`, the scalar order.
            #[target_feature(enable = "neon")]
            fn side(x: $reg, w: $reg, f: $reg) -> $reg {
                $mul(w, $add($sub($set1(1.0), x), $div(x, f)))
            }

            #[target_feature(enable = "neon")]
            pub(super) fn pauli(a: &[$ty; $n], b: &[$ty; $n], k: $ty) -> [$ty; $n] {
                let g = abs($sub(load(a), load(b)));
                save($mul($add(g, g), $set1(k)))
            }

            #[target_feature(enable = "neon")]
            pub(super) fn discrim(p: &[$ty; $n], q: &[$ty; $n], c: [$ty; 4]) -> [$ty; $n] {
                let [prior, v, f, fm1] = c;
                let (p, q, one, f) = (load(p), load(q), $set1(1.0), $set1(f));
                let (prior, v) = ($set1(prior), $set1(v));
                let c0 = $sub(side(p, prior, f), side(q, v, f));
                let c1 = $div($sub($mul(prior, p), $mul(v, q)), f);
                let s = $add(abs(c0), $mul($set1(fm1), abs(c1)));
                save($min($mul($add(one, s), $set1(0.5)), one))
            }
        }
    };
}

kernels!(
    k64,
    f64,
    2,
    vld1q_f64,
    vdupq_n_f64,
    vsubq_f64,
    vaddq_f64,
    vmulq_f64,
    vdivq_f64,
    vabsq_f64,
    vminq_f64,
    vst1q_f64,
    float64x2_t
);
kernels!(
    k32,
    f32,
    4,
    vld1q_f32,
    vdupq_n_f32,
    vsubq_f32,
    vaddq_f32,
    vmulq_f32,
    vdivq_f32,
    vabsq_f32,
    vminq_f32,
    vst1q_f32,
    float32x4_t
);

/// Converts a full group of lanes to the kernel type `X`; none when the group is short.
fn group<T: Float, X: Float, const N: usize>(c: &[T]) -> Option<[X; N]> {
    let c: &[T; N] = c.try_into().ok()?;
    Some(c.map(|v| X::from_f64(v.to_f64())))
}

/// Runs the groups of `N` lanes through `kern`; other lanes and invalid groups use `scalar`.
fn drive<T: Float, X: Float, const N: usize>(
    (p, q): (&[T], &[T]),
    out: &mut [Result<T, Error>],
    op: &Op<T>,
    scalar: &impl Fn(T, T) -> Result<T, Error>,
    kern: impl Fn(&[X; N], &[X; N]) -> [X; N],
) {
    for ((pc, qc), oc) in p.chunks(N).zip(q.chunks(N)).zip(out.chunks_mut(N)) {
        let all_valid = pc.iter().zip(qc).all(|(&a, &b)| op.valid(a, b));
        if let (true, Some(a), Some(b)) = (all_valid, group::<T, X, N>(pc), group::<T, X, N>(qc)) {
            for (o, v) in oc.iter_mut().zip(kern(&a, &b)) {
                *o = Ok(T::from_f64(v.to_f64()));
            }
        } else {
            for ((&a, &b), o) in pc.iter().zip(qc).zip(oc) {
                *o = scalar(a, b);
            }
        }
    }
}

/// Runs the lane function `op` on all lanes. NEON is present on every ARM64 target.
pub(super) fn run<T: Float, F: Fn(T, T) -> Result<T, Error>>(
    p: &[T],
    q: &[T],
    out: &mut [Result<T, Error>],
    op: &Op<T>,
    scalar: &F,
) {
    let wide = size_of::<T>() == 8;
    let args = (p, q);
    let to32 = |v: T| f32::from_f64(v.to_f64());
    match (op, wide) {
        (Op::Pauli { k }, true) => drive(args, out, op, scalar, |a, b| {
            // SAFETY: NEON is present on every ARM64 target.
            unsafe { k64::pauli(a, b, k.to_f64()) }
        }),
        (Op::Pauli { k }, false) => drive(args, out, op, scalar, |a, b| {
            // SAFETY: NEON is present on every ARM64 target.
            unsafe { k32::pauli(a, b, to32(*k)) }
        }),
        (Op::Discrim { prior, f }, true) => drive(args, out, op, scalar, |a, b| {
            let c = [*prior, T::ONE - *prior, *f, *f - T::ONE].map(Float::to_f64);
            // SAFETY: NEON is present on every ARM64 target.
            unsafe { k64::discrim(a, b, c) }
        }),
        (Op::Discrim { prior, f }, false) => drive(args, out, op, scalar, |a, b| {
            let c = [*prior, T::ONE - *prior, *f, *f - T::ONE].map(to32);
            // SAFETY: NEON is present on every ARM64 target.
            unsafe { k32::discrim(a, b, c) }
        }),
    }
}
