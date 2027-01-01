//! Independent derivative checks and edge cases for the uncertainty forms.

#[cfg(test)]
mod common;

use num_core::measured::{Measured, WarningKind};
use ricemath_diamond::uncertain::{
    UncertainFailure, dephasing_diamond_u, depolarizing_diamond_u, depolarizing_discrimination_u,
};
use ricemath_diamond::{discrim, pauli};

fn m(value: f64, std_dev: f64) -> Measured<f64> {
    Measured::new(value, std_dev).unwrap()
}

#[test]
fn diamond_matches_the_analytic_slope_and_the_plain_value() {
    // Away from p = q, the slope magnitudes are 2(d^2-1)/d^2 and 2(d-1)/d.
    for d in [1, 2, 4, 16] {
        for (p, q) in [(0.2, 0.6), (0.8, 0.1)] {
            let dimension = f64::from(u32::try_from(d).unwrap());
            let r = depolarizing_diamond_u(d, m(p, 0.01), m(q, 0.02)).unwrap();
            let plain = pauli::depolarizing_diamond(d, p, q).unwrap();
            assert_eq!(r.value.to_bits(), plain.to_bits());
            let want = 2.0 * (1.0 - 1.0 / (dimension * dimension)) * libm::hypot(0.01, 0.02);
            assert!((r.std_dev - want).abs() <= 1e-6 * want.max(f64::EPSILON));
            let r = dephasing_diamond_u(d, m(p, 0.01), m(q, 0.02)).unwrap();
            let plain = pauli::dephasing_diamond(d, p, q).unwrap();
            assert_eq!(r.value.to_bits(), plain.to_bits());
            let want = 2.0 * (1.0 - 1.0 / dimension) * libm::hypot(0.01, 0.02);
            assert!((r.std_dev - want).abs() <= 1e-6 * want.max(f64::EPSILON));
        }
    }
}

#[test]
fn discrimination_matches_the_analytic_slope_and_the_plain_value() {
    // For d=2, c0>0 and c1<0 here, so f=1/2+prior/2-3 prior p/4+3(1-prior)q/4.
    for (prior, p, q) in [(0.5, 0.2, 0.6), (0.4, 0.1, 0.8)] {
        let r = depolarizing_discrimination_u(m(prior, 0.01), 2, m(p, 0.02), m(q, 0.03)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            discrim::depolarizing_discrimination(prior, 2, p, q)
                .unwrap()
                .to_bits()
        );
        let want = libm::hypot(
            (0.5 - 0.75 * (p + q)) * 0.01,
            libm::hypot(0.75 * prior * 0.02, 0.75 * (1.0 - prior) * 0.03),
        );
        assert!((r.std_dev - want).abs() <= 1e-6 * want);
    }
}

#[test]
fn corners_bad_inputs_and_exact_inputs() {
    for form in [depolarizing_diamond_u, dephasing_diamond_u] {
        assert!(matches!(
            form(2, m(0.4, 0.01), m(0.4, 0.01)),
            Err(UncertainFailure::Propagation(_))
        ));
        assert!(matches!(
            form(0, m(0.4, 0.01), m(0.5, 0.01)),
            Err(UncertainFailure::Input(_))
        ));
        let r = form(2, m(0.4, 0.0), m(0.4, 0.0)).unwrap();
        assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
        assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
    }
    let plain = discrim::depolarizing_discrimination(0.5_f64, 2, 0.4, 0.4).unwrap();
    let r = depolarizing_discrimination_u(m(0.5, 0.0), 2, m(0.4, 0.0), m(0.4, 0.0)).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        depolarizing_discrimination_u(m(-0.1, 0.01), 2, m(0.2, 0.01), m(0.6, 0.01)),
        Err(UncertainFailure::Input(_))
    ));
}

#[test]
fn domain_boundary_has_one_sided_slopes_and_a_warning() {
    let r = depolarizing_discrimination_u(m(0.5, 0.01), 2, m(0.0, 0.01), m(0.6, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "p");
    let want = libm::hypot(0.05 * 0.01, libm::hypot(0.375 * 0.01, 0.375 * 0.01));
    assert!((r.std_dev - want).abs() <= 1e-6 * want);
}
