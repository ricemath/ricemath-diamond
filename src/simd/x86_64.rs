//! AVX2 lane kernels. Each lane does the operations of the scalar function in the same order:
//! no fused multiply-add and no reordered sum. Only whole vectors run here; the caller does the
//! rest of a chunk with the scalar function.

use core::arch::x86_64::{
    __m256, __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_andnot_pd, _mm256_andnot_ps,
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_min_pd, _mm256_min_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::Float;
use crate::batch::kernel::Lane;

/// True when the processor has AVX2.
pub(crate) fn available() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

/// Casts a slice of `T` to a slice of `U`.
///
/// # Safety
///
/// `T` and `U` must have the same size and alignment, and every bit pattern of `T` must be a
/// valid `U`.
unsafe fn cast<T, U>(s: &[T]) -> &[U] {
    // SAFETY: the caller promises the same layout; the length and the lifetime do not change.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}

/// The mutable form of [`cast`], with the same contract.
///
/// # Safety
///
/// As for [`cast`].
unsafe fn cast_mut<T, U>(s: &mut [T]) -> &mut [U] {
    // SAFETY: the caller promises the same layout; the length and the lifetime do not change.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

macro_rules! kernels {
    ($ty:ty, $vec:ty, $n:expr, $set1:ident, $load:ident, $store:ident, $add:ident, $sub:ident,
     $mul:ident, $div:ident, $min:ident, $andnot:ident, $diamond:ident, $discr:ident) => {
        #[target_feature(enable = "avx2")]
        fn $diamond(k: $ty, p: &[$ty], q: &[$ty], o: &mut [$ty]) -> usize {
            let (kv, sign): ($vec, $vec) = ($set1(k), $set1(-0.0));
            let mut done = 0;
            for ((pc, qc), oc) in p
                .chunks_exact($n)
                .zip(q.chunks_exact($n))
                .zip(o.chunks_exact_mut($n))
            {
                // SAFETY: the chunk holds exactly the lanes of one vector; the load is unaligned.
                let a = unsafe { $load(pc.as_ptr()) };
                // SAFETY: the chunk holds exactly the lanes of one vector; the load is unaligned.
                let b = unsafe { $load(qc.as_ptr()) };
                let g = $andnot(sign, $sub(a, b));
                let r = $mul($add(g, g), kv);
                // SAFETY: `oc` holds exactly the lanes of one vector; the store is unaligned.
                unsafe { $store(oc.as_mut_ptr(), r) };
                done += $n;
            }
            done
        }

        #[target_feature(enable = "avx2")]
        fn $discr(a: [$ty; 3], p: &[$ty], q: &[$ty], o: &mut [$ty]) -> usize {
            let [prior, f, one] = a;
            let (pv, fv, ov) = ($set1(prior), $set1(f), $set1(one));
            let (vv, sign, half): ($vec, $vec, $vec) =
                ($set1(one - prior), $set1(-0.0), $set1(0.5));
            let mut done = 0;
            for ((pc, qc), oc) in p
                .chunks_exact($n)
                .zip(q.chunks_exact($n))
                .zip(o.chunks_exact_mut($n))
            {
                // SAFETY: the chunk holds exactly the lanes of one vector; the load is unaligned.
                let x = unsafe { $load(pc.as_ptr()) };
                // SAFETY: the chunk holds exactly the lanes of one vector; the load is unaligned.
                let y = unsafe { $load(qc.as_ptr()) };
                let tx = $add($sub(ov, x), $div(x, fv));
                let ty = $add($sub(ov, y), $div(y, fv));
                let c0 = $sub($mul(pv, tx), $mul(vv, ty));
                let c1 = $div($sub($mul(pv, x), $mul(vv, y)), fv);
                let s = $add($andnot(sign, c0), $mul($sub(fv, ov), $andnot(sign, c1)));
                let r = $min($mul($add(ov, s), half), ov);
                // SAFETY: `oc` holds exactly the lanes of one vector; the store is unaligned.
                unsafe { $store(oc.as_mut_ptr(), r) };
                done += $n;
            }
            done
        }
    };
}

kernels!(
    f64,
    __m256d,
    4,
    _mm256_set1_pd,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_min_pd,
    _mm256_andnot_pd,
    diamond_f64,
    discr_f64
);
kernels!(
    f32,
    __m256,
    8,
    _mm256_set1_ps,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_min_ps,
    _mm256_andnot_ps,
    diamond_f32,
    discr_f32
);

/// Fills `o` with the lane values for whole vectors and returns how many lanes it wrote. It
/// returns 0 when the processor has no AVX2. The caller checked the lengths and the inputs.
pub(crate) fn compute<T: Float>(lane: Lane<T>, p: &[T], q: &[T], o: &mut [T]) -> usize {
    if !available() {
        return 0;
    }
    let (diamond, a) = match lane {
        Lane::Diamond(k) => (true, [k, T::ZERO, T::ZERO]),
        Lane::Discr(prior, f) => (false, [prior, f, T::ONE]),
    };
    if size_of::<T>() == 8 {
        // SAFETY: `Float` is sealed to f32 and f64; size 8 means f64.
        let p = unsafe { cast::<T, f64>(p) };
        // SAFETY: as above, for `q`.
        let q = unsafe { cast::<T, f64>(q) };
        // SAFETY: as above, for the arguments.
        let a = unsafe { cast::<T, f64>(&a) };
        // SAFETY: as above, for the output slice.
        let o = unsafe { cast_mut::<T, f64>(o) };
        let &[a0, a1, a2] = a else { return 0 };
        if diamond {
            // SAFETY: AVX2 is present (checked above).
            unsafe { diamond_f64(a0, p, q, o) }
        } else {
            // SAFETY: AVX2 is present (checked above).
            unsafe { discr_f64([a0, a1, a2], p, q, o) }
        }
    } else {
        // SAFETY: `Float` is sealed to f32 and f64; size 4 means f32.
        let p = unsafe { cast::<T, f32>(p) };
        // SAFETY: as above, for `q`.
        let q = unsafe { cast::<T, f32>(q) };
        // SAFETY: as above, for the arguments.
        let a = unsafe { cast::<T, f32>(&a) };
        // SAFETY: as above, for the output slice.
        let o = unsafe { cast_mut::<T, f32>(o) };
        let &[a0, a1, a2] = a else { return 0 };
        if diamond {
            // SAFETY: AVX2 is present (checked above).
            unsafe { diamond_f32(a0, p, q, o) }
        } else {
            // SAFETY: AVX2 is present (checked above).
            unsafe { discr_f32([a0, a1, a2], p, q, o) }
        }
    }
}
