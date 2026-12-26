//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a numeric result has the same bits on every platform; the sign and payload of a NaN can differ.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// Units, range and layout: the trait has no units; it is implemented only for `f32` and `f64`
/// (IEEE 754 binary32 and binary64), and every function computes in the caller type.
pub trait Float:
    Copy
    + Debug
    + Display
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    ///
    /// Units, range and layout: dimensionless, exactly 0.
    const ZERO: Self;
    /// 1.
    ///
    /// Units, range and layout: dimensionless, exactly 1.
    const ONE: Self;
    /// 2.
    ///
    /// Units, range and layout: dimensionless, exactly 2.
    const TWO: Self;
    /// 1/2.
    ///
    /// Units, range and layout: dimensionless, exactly 0.5.
    const HALF: Self;
    /// A quiet NaN.
    ///
    /// Units, range and layout: dimensionless, a quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    ///
    /// Units, range and layout: dimensionless, positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    ///
    /// Units, range and layout: dimensionless, `2^-23` for `f32` and `2^-52` for `f64`.
    const EPSILON: Self;
    /// The largest finite value.
    ///
    /// Units, range and layout: dimensionless, the largest finite value of the type.
    const MAX: Self;
    /// The smallest positive normal value.
    ///
    /// Units, range and layout: dimensionless, `2^-126` for `f32` and `2^-1022` for `f64`.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    ///
    /// Units, range and layout: a count of bits, 24 for `f32` and 53 for `f64`.
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    ///
    /// Units, range and layout: any `f64`; the result has the units of `v`, rounded to nearest;
    /// out-of-range values give infinity.
    fn from_f64(v: f64) -> Self;
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    ///
    /// Units, range and layout: a count in `0..=u32::MAX`; the result is dimensionless.
    fn from_u32(v: u32) -> Self;
    /// The value of a count (exact up to `2^24` for `f32`); infinity when `v > u32::MAX`.
    ///
    /// Units, range and layout: a count of any `usize`; the result is dimensionless, infinity above
    /// `u32::MAX`.
    fn from_usize(v: usize) -> Self;
    /// The value as `f64` (exact).
    ///
    /// Units, range and layout: any value; the result has the units of `self`, exact.
    fn to_f64(self) -> f64;
    /// The absolute value.
    ///
    /// Units, range and layout: any value; the result has the units of `self`, in `[0, inf]` or
    /// NaN.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    ///
    /// Units, range and layout: two values in the same units; the result has those units.
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    ///
    /// Units, range and layout: two values in the same units; the result has those units.
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    ///
    /// Units, range and layout: `self` in `[0, inf]`; the result has the square root of its units;
    /// a negative input gives NaN.
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    ///
    /// Units, range and layout: two values in the same units; the result has those units, in `[0,
    /// inf]` or NaN.
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    ///
    /// Units, range and layout: `self` is dimensionless, any value; the result is in `[0, inf]`.
    #[must_use]
    fn exp(self) -> Self;
    /// The natural logarithm (libm).
    ///
    /// Units, range and layout: `self` is dimensionless in `[0, inf]`; the result is in `[-inf,
    /// inf]`; a negative input gives NaN.
    #[must_use]
    fn ln(self) -> Self;
    /// The base-2 logarithm (libm).
    ///
    /// Units, range and layout: `self` is dimensionless in `[0, inf]`; the result is in `[-inf,
    /// inf]`; a negative input gives NaN.
    #[must_use]
    fn log2(self) -> Self;
    /// `self` raised to the power `y` (libm).
    ///
    /// Units, range and layout: `self` and `y` are dimensionless; a negative `self` with a
    /// non-integer `y` gives NaN.
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// The sine of `self` in radians (libm).
    ///
    /// Units, range and layout: `self` is an angle in radians, any finite value; the result is
    /// dimensionless in `[-1, 1]`.
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine of `self` in radians (libm).
    ///
    /// Units, range and layout: `self` is an angle in radians, any finite value; the result is
    /// dimensionless in `[-1, 1]`.
    #[must_use]
    fn cos(self) -> Self;
    /// The largest integer value at most `self` (libm).
    ///
    /// Units, range and layout: any value; the result has the units of `self` and an integer value.
    #[must_use]
    fn floor(self) -> Self;
    /// The exponent `e` with `self = f 2^e` and `|f|` in `[1/2, 1)` (libm `frexp`); 0 for 0.
    ///
    /// Units, range and layout: any finite value; the result is a binary exponent (no units), 0 for
    /// 0.
    fn exponent(self) -> i32;
    /// `self 2^n`, exact unless the result overflows or is subnormal (libm `scalbn`).
    ///
    /// Units, range and layout: `n` is a binary exponent (no units); the result has the units of
    /// `self`.
    #[must_use]
    fn scale_pow2(self, n: i32) -> Self;
    /// True for NaN.
    ///
    /// Units, range and layout: any value; the result is a flag.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    ///
    /// Units, range and layout: any value; the result is a flag.
    fn is_finite(self) -> bool;
}

macro_rules! impl_common {
    ($t:ty, $bits:ty) => {
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const TWO: Self = 2.0;
        const HALF: Self = 0.5;
        const NAN: Self = <$t>::NAN;
        const INFINITY: Self = <$t>::INFINITY;
        const EPSILON: Self = <$t>::EPSILON;
        const MAX: Self = <$t>::MAX;
        const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

        #[inline]
        fn from_u32(v: u32) -> Self {
            Self::from_f64(f64::from(v))
        }
        #[inline]
        fn from_usize(v: usize) -> Self {
            u32::try_from(v).map_or(Self::INFINITY, Self::from_u32)
        }
        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn min(self, other: Self) -> Self {
            if self < other { self } else { other }
        }
        #[inline]
        fn max(self, other: Self) -> Self {
            if self > other { self } else { other }
        }
        #[inline]
        fn is_nan(self) -> bool {
            <$t>::is_nan(self)
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

macro_rules! impl_libm {
    ($sqrt:path, $hypot:path, $exp:path, $ln:path, $log2:path, $pow:path, $frexp:path,
     $scalbn:path, $sin:path, $cos:path, $floor:path) => {
        #[inline]
        fn sqrt(self) -> Self {
            $sqrt(self)
        }
        #[inline]
        fn hypot(self, other: Self) -> Self {
            $hypot(self, other)
        }
        #[inline]
        fn exp(self) -> Self {
            $exp(self)
        }
        #[inline]
        fn ln(self) -> Self {
            $ln(self)
        }
        #[inline]
        fn log2(self) -> Self {
            $log2(self)
        }
        #[inline]
        fn powf(self, y: Self) -> Self {
            $pow(self, y)
        }
        #[inline]
        fn sin(self) -> Self {
            $sin(self)
        }
        #[inline]
        fn cos(self) -> Self {
            $cos(self)
        }
        #[inline]
        fn floor(self) -> Self {
            $floor(self)
        }
        #[inline]
        fn exponent(self) -> i32 {
            $frexp(self).1
        }
        #[inline]
        fn scale_pow2(self, n: i32) -> Self {
            $scalbn(self, n)
        }
    };
}

impl Float for f32 {
    impl_common!(f32, u32);
    impl_libm!(
        libm::sqrtf,
        libm::hypotf,
        libm::expf,
        libm::logf,
        libm::log2f,
        libm::powf,
        libm::frexpf,
        libm::scalbnf,
        libm::sinf,
        libm::cosf,
        libm::floorf
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
        )]
        {
            v as f32
        }
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Float for f64 {
    impl_common!(f64, u64);
    impl_libm!(
        libm::sqrt,
        libm::hypot,
        libm::exp,
        libm::log,
        libm::log2,
        libm::pow,
        libm::frexp,
        libm::scalbn,
        libm::sin,
        libm::cos,
        libm::floor
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::hypot(3e30_f32, 4e30), 5e30));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::log2(8.0_f64), 3.0));
        assert!(same(Float::log2(0.25_f32), -2.0));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
        assert!(same(Float::powf(2.0_f32, 3.0), 8.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::floor(-1.5_f64), -2.0));
        assert!(same(Float::floor(2.5_f32), 2.0));
    }

    #[test]
    fn exponent_and_scaling_are_exact() {
        assert_eq!(Float::exponent(1.0_f64), 1);
        assert_eq!(Float::exponent(0.75_f32), 0);
        assert_eq!(Float::exponent(-6.0_f64), 3);
        assert_eq!(Float::exponent(0.0_f64), 0);
        assert!(same(Float::scale_pow2(0.75_f64, 4), 12.0));
        assert!(same(Float::scale_pow2(3.0_f32, -2), 0.75));
        assert!(same(Float::scale_pow2(1.0_f32, 200), f32::INFINITY));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5_f32));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_u32(3), 3.0));
        assert!(same(<f64 as Float>::from_usize(64), 64.0));
        assert!(same(<f32 as Float>::from_usize(5), 5.0));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert!(Float::is_finite(<f32 as Float>::MAX));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }

    #[test]
    fn from_f64_f32_matches_the_hardware_rounding() {
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        for e in [
            0_u64, 1, 2, 800, 896, 897, 898, 920, 950, 969, 970, 971, 1000, 1023, 1150, 1151, 1152,
            1500, 2046, 2047,
        ] {
            for f in [
                0_u64,
                1,
                0x1f_ffff_ffff,
                0x2000_0000,
                0x1fff_ffff,
                0x2000_0001,
                0xf_ffff_ffff_ffff,
                0xf_ffff_e000_0000,
                1 << 51,
            ] {
                for s in [0_u64, 1] {
                    check_rounding((s << 63) | (e << 52) | f);
                }
            }
        }
        for _ in 0..200_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            check_rounding(x);
        }
    }

    fn check_rounding(b: u64) {
        let v = f64::from_bits(b);
        let got = <f32 as Float>::from_f64(v);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the cast is the expected hardware rounding result under test"
        )]
        let expected = v as f32;
        if expected.is_nan() {
            // IEEE 754 leaves the sign and payload of a NaN from a conversion open
            // (RISC-V and x86-64 differ), so only the NaN class is compared.
            assert!(got.is_nan(), "{b:#x}");
        } else {
            assert_eq!(got.to_bits(), expected.to_bits(), "{b:#x}");
        }
    }

    #[test]
    fn nan_input_gives_nan_and_negative_zero_keeps_its_sign() {
        let nan = <f32 as Float>::from_f64(f64::from_bits(0xfff0_0000_0000_0001));
        assert!(nan.is_nan());
        let neg_zero = <f32 as Float>::from_f64(-0.0);
        assert_eq!(neg_zero.to_bits(), (-0.0_f32).to_bits());
    }
}
