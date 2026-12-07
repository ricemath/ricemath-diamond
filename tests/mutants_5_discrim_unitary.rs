//! Observable boundary and matrix regressions for the fifth mutation group.

#[cfg(test)]
mod common;

use ricemath_diamond::discrim::{
    copies_for_perfect_discrimination, unitary_diamond_copies_from_phases,
};
use ricemath_diamond::pauli::weyl_channel_choi;
use ricemath_diamond::{Complex, Float, unitary_diamond_from_phases};

fn weyl_identity<T: Float>() {
    // A point mass on S^0 C^0 is the identity channel: J = |Omega><Omega|.
    for d in 2..=4 {
        let mut weights = vec![T::ZERO; d * d];
        weights[0] = T::ONE;
        let mut out = common::zeros(d.pow(4));
        weyl_channel_choi(d, &weights, &mut out).unwrap();
        for (row, entries) in out.chunks_exact(d * d).enumerate() {
            for (col, entry) in entries.iter().enumerate() {
                let want = if row % (d + 1) == 0 && col % (d + 1) == 0 {
                    T::ONE
                } else {
                    T::ZERO
                };
                assert_eq!(entry.re.to_f64().to_bits(), want.to_f64().to_bits());
                assert_eq!(entry.im.to_f64().to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}

#[test]
fn weyl_identity_has_all_maximally_entangled_coherences() {
    weyl_identity::<f64>();
    weyl_identity::<f32>();
}

#[test]
fn repeated_and_antipodal_phases_preserve_exact_distances() {
    let pi = core::f64::consts::PI;
    for phases in [vec![0.0, pi], vec![pi, 0.0, pi, 0.0]] {
        assert_eq!(
            unitary_diamond_from_phases(&phases).unwrap().to_bits(),
            2.0_f64.to_bits()
        );
        assert_eq!(
            unitary_diamond_copies_from_phases(&phases, 1)
                .unwrap()
                .to_bits(),
            2.0_f64.to_bits()
        );
        assert_eq!(copies_for_perfect_discrimination(&phases), Ok(1));
    }
}

#[test]
fn coincident_phases_have_positive_zero_distance() {
    for phases in [[0.0_f64, 0.0], [1.0, 1.0], [-0.0, 0.0]] {
        assert_eq!(
            unitary_diamond_from_phases(&phases).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            unitary_diamond_copies_from_phases(&phases, 1)
                .unwrap()
                .to_bits(),
            0.0_f64.to_bits()
        );
    }
}

#[test]
fn complex_zero_has_positive_zero_components() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    let z = Complex::<f32>::zero();
    assert_eq!(z.re.to_bits(), 0.0_f32.to_bits());
    assert_eq!(z.im.to_bits(), 0.0_f32.to_bits());
}
