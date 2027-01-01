//! Analytic derivative and domain checks for the third uncertainty group.
#![cfg(test)]

#[cfg(test)]
mod common;

use num_core::measured::{Measured, WarningKind};
use ricemath_diamond::pauli;
use ricemath_diamond::uncertain::{
    UncertainFailure, pauli_diagonal_diamond_u, qubit_ptm_diamond_u, weyl_channel_diamond_u,
};

fn m(value: f64, deviation: f64) -> Measured<f64> {
    Measured::new(value, deviation).unwrap()
}

#[test]
fn coefficient_sum_has_unit_slope_magnitudes() {
    for n in [1, 2, 3, 4] {
        let count = 4_usize.pow(n);
        let c: Vec<_> = (0..count)
            .map(|i| m(if i % 2 == 0 { 0.2 } else { -0.3 }, 0.001))
            .collect();
        let values: Vec<_> = c.iter().map(Measured::value).collect();
        let r = pauli_diagonal_diamond_u(n as usize, &c).unwrap();
        assert_eq!(
            r.value.to_bits(),
            pauli::pauli_diagonal_diamond(n as usize, &values)
                .unwrap()
                .to_bits()
        );
        let want = f64::from(u32::try_from(count).unwrap()).sqrt() * 0.001;
        assert!((r.std_dev - want).abs() <= 1e-6 * want);
    }
}

#[test]
fn weyl_sum_has_unit_slope_magnitudes() {
    for d in [1, 2, 3, 16] {
        let p = vec![m(0.2, 0.001); d * d];
        let q = vec![m(0.3, 0.002); d * d];
        let r = weyl_channel_diamond_u(d, &p, &q).unwrap();
        assert_eq!(
            r.value.to_bits(),
            pauli::weyl_channel_diamond(d, &vec![0.2_f64; d * d], &vec![0.3; d * d])
                .unwrap()
                .to_bits()
        );
        let want = f64::from(u32::try_from(d).unwrap()) * libm::hypot(0.001, 0.002);
        assert!((r.std_dev - want).abs() <= 1e-6 * want);
    }
}

#[test]
fn ptm_fixed_fields_match_the_linear_piece() {
    // For differences (0.6, 0.2, 0.1), the four signs are +,+,-,-: f = x.
    let a = [m(0.6, 0.001), m(0.2, 0.002), m(0.1, 0.003)];
    let b = [m(0.0, 0.004); 3];
    let r = qubit_ptm_diamond_u(&a, &b).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pauli::qubit_ptm_diamond(&a.map(|x| x.value()), &b.map(|x| x.value()))
            .unwrap()
            .to_bits()
    );
    let want = libm::hypot(0.001, 0.004);
    assert!((r.std_dev - want).abs() <= 1e-6 * want);
    // All signs +,-,-,-: each of the six derivative magnitudes is one half.
    let a = [m(0.3, 0.001), m(0.2, 0.002), m(0.2, 0.003)];
    let r = qubit_ptm_diamond_u(&a, &b).unwrap();
    let want = 0.5
        * (0.001_f64.powi(2) + 0.002_f64.powi(2) + 0.003_f64.powi(2) + 3.0 * 0.004_f64.powi(2))
            .sqrt();
    assert!((r.std_dev - want).abs() <= 1e-6 * want);
}

#[test]
fn exact_corners_uncertain_corners_and_bad_inputs() {
    let zero = m(0.0, 0.0);
    assert!(matches!(
        pauli_diagonal_diamond_u(1, &[m(0.0, 0.1); 4]),
        Err(UncertainFailure::Propagation(_))
    ));
    assert!(matches!(
        weyl_channel_diamond_u(2, &[m(0.2, 0.1); 4], &[m(0.2, 0.0); 4]),
        Err(UncertainFailure::Propagation(_))
    ));
    assert!(matches!(
        qubit_ptm_diamond_u(&[m(0.0, 0.1); 3], &[zero; 3]),
        Err(UncertainFailure::Propagation(_))
    ));
    for r in [
        pauli_diagonal_diamond_u(1, &[zero; 4]),
        weyl_channel_diamond_u(2, &[zero; 4], &[zero; 4]),
        qubit_ptm_diamond_u(&[zero; 3], &[zero; 3]),
    ] {
        let r = r.unwrap();
        assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    assert!(matches!(
        pauli_diagonal_diamond_u(0, &[]),
        Err(UncertainFailure::Input(_))
    ));
    assert!(matches!(
        pauli_diagonal_diamond_u(1, &[]),
        Err(UncertainFailure::Input(_))
    ));
    assert!(matches!(
        weyl_channel_diamond_u(0, &[], &[]),
        Err(UncertainFailure::Input(_))
    ));
    assert!(matches!(
        weyl_channel_diamond_u(2, &[m(-0.1, 0.0); 4], &[zero; 4]),
        Err(UncertainFailure::Input(_))
    ));
    let r = weyl_channel_diamond_u(1, &[m(0.0, 0.1)], &[m(0.5, 0.0)]).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "p");
}

#[test]
fn mixed_exact_coefficients_and_overflow() {
    let c = [m(0.0, 0.0), m(-0.2, 0.003), m(0.4, 0.004), m(0.0, 0.0)];
    let r = pauli_diagonal_diamond_u(1, &c).unwrap();
    assert!((r.std_dev - 0.005).abs() <= 1e-6 * 0.005);
    assert!(matches!(
        pauli_diagonal_diamond_u(1, &[m(0.2, f64::MAX); 4]),
        Err(UncertainFailure::Propagation(_))
    ));
    assert!(matches!(
        weyl_channel_diamond_u(1, &[m(0.2, f64::MAX)], &[m(0.3, f64::MAX)]),
        Err(UncertainFailure::Propagation(_))
    ));
    for (d, p, q) in [
        (2, vec![], vec![m(0.0, 0.0); 4]),
        (2, vec![m(0.0, 0.0); 4], vec![]),
        (2, vec![m(0.2, 0.0); 4], vec![m(1.1, 0.0); 4]),
        (17, vec![], vec![]),
    ] {
        let pv: Vec<_> = p.iter().map(Measured::value).collect();
        let qv: Vec<_> = q.iter().map(Measured::value).collect();
        assert_eq!(
            weyl_channel_diamond_u(d, &p, &q),
            pauli::weyl_channel_diamond(d, &pv, &qv)
                .map(|value| num_core::measured::Uncertain {
                    value,
                    std_dev: 0.0,
                    warning: None
                })
                .map_err(UncertainFailure::Input)
        );
    }
}
