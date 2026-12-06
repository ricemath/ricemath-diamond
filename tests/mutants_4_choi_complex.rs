//! Boundary checks supporting the equivalence analysis of the Choi and complex mutants.

#[cfg(test)]
mod common;

use ricemath_diamond::{Complex, Float, choi_from_kraus};

/// Given either supported float type, zero and default both have two positive-zero parts.
#[test]
fn zero_and_default_have_positive_zero_bits() {
    let zero = Complex::<f32>::zero();
    let default = Complex::<f32>::default();
    assert_eq!(zero.re.to_bits(), 0.0_f32.to_bits());
    assert_eq!(zero.im.to_bits(), 0.0_f32.to_bits());
    assert_eq!(default.re.to_bits(), zero.re.to_bits());
    assert_eq!(default.im.to_bits(), zero.im.to_bits());

    let zero = Complex::<f64>::zero();
    let default = Complex::<f64>::default();
    assert_eq!(zero.re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(zero.im.to_bits(), 0.0_f64.to_bits());
    assert_eq!(default.re.to_bits(), zero.re.to_bits());
    assert_eq!(default.im.to_bits(), zero.im.to_bits());
}

fn check_rectangular_kraus<T: Float>() {
    // Two basis preparations give endpoint diagonal entries; all entries are exact.
    // Exercise block = 1 (no change in loop count), rectangular blocks and MAX_DIM.
    for d_out in [1, 2, 16] {
        let mut kraus = [Complex::<T>::zero(); 32];
        kraus[0] = Complex::one();
        kraus[d_out + d_out - 1] = Complex::one();
        let sentinel = Complex::new(T::from_u32(7), T::from_u32(9));
        let mut out = [sentinel; 257];
        choi_from_kraus(1, d_out, &kraus[..2 * d_out], &mut out).unwrap();
        for row in 0..d_out {
            for col in 0..d_out {
                let expected = if row == col && (row == 0 || row == d_out - 1) {
                    if d_out == 1 { 2.0_f64 } else { 1.0_f64 }
                } else {
                    0.0_f64
                };
                let value = out[row * d_out + col];
                assert_eq!(value.re.to_f64().to_bits(), expected.to_bits());
                assert_eq!(value.im.to_f64().to_bits(), 0.0_f64.to_bits());
            }
        }
        for value in &out[d_out * d_out..] {
            assert_eq!(value.re.to_f64().to_bits(), 7.0_f64.to_bits());
            assert_eq!(value.im.to_f64().to_bits(), 9.0_f64.to_bits());
        }
    }
}

/// Given exact basis Kraus blocks, construction returns the exact matrix and preserves the tail.
#[test]
fn rectangular_kraus_at_dimension_boundaries() {
    check_rectangular_kraus::<f32>();
    check_rectangular_kraus::<f64>();
}

fn check_cancellation<T: Float>() {
    let kraus = [
        Complex::new(T::ONE, -T::ZERO),
        Complex::new(-T::ZERO, T::ONE),
        Complex::new(T::ONE, T::ZERO),
        Complex::new(T::ZERO, -T::ONE),
    ];
    // The two opposite phases cancel off the diagonal, leaving twice the identity.
    let mut out = [Complex::<T>::zero(); 4];
    choi_from_kraus(2, 1, &kraus, &mut out).unwrap();
    for (value, expected) in out.iter().zip([2.0_f64, 0.0, 0.0, 2.0]) {
        assert_eq!(value.re.to_f64().to_bits(), expected.to_bits());
        assert_eq!(value.im.to_f64().to_bits(), 0.0_f64.to_bits());
    }
}

/// Given opposite Kraus phases and signed zeros, exact cancellation yields positive zeros.
#[test]
fn kraus_cancellation_has_positive_zero_bits() {
    check_cancellation::<f32>();
    check_cancellation::<f64>();
}
