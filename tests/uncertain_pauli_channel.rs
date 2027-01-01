//! Analytic propagation and boundary checks for measured Pauli probabilities.

#[cfg(test)]
mod common;

use num_core::measured::{Measured, WarningKind};
use ricemath_diamond::pauli::pauli_channel_diamond;
use ricemath_diamond::uncertain::{UncertainFailure, pauli_channel_diamond_u};

fn measured(value: f64, deviation: f64) -> Measured<f64> {
    Measured::new(value, deviation).unwrap()
}

#[test]
fn independent_sum_has_unit_derivative_magnitudes_and_plain_value_bits() {
    // Every nonzero |p_i-q_i| has derivative magnitudes one in both inputs.
    for n in 1_u32..=4 {
        let count = 4_usize.pow(n);
        let p: Vec<_> = (0..count)
            .map(|i| measured(if i % 2 == 0 { 0.3 } else { 0.6 }, 0.001))
            .collect();
        let q = vec![measured(0.4, 0.002); count];
        let values: Vec<_> = p.iter().map(Measured::value).collect();
        let plain =
            pauli_channel_diamond(usize::try_from(n).unwrap(), &values, &vec![0.4; count]).unwrap();
        let result = pauli_channel_diamond_u(usize::try_from(n).unwrap(), &p, &q).unwrap();
        assert_eq!(result.value.to_bits(), plain.to_bits());
        let want = (f64::from(u32::try_from(count).unwrap())
            * (0.001_f64.powi(2) + 0.002_f64.powi(2)))
        .sqrt();
        assert!((result.std_dev - want).abs() <= 1e-6 * want);
        assert!(result.warning.is_none());
    }
}

#[test]
fn measured_ties_fail_but_exact_ties_have_no_slope_to_propagate() {
    let exact = [measured(0.25, 0.0); 4];
    let result = pauli_channel_diamond_u(1, &exact, &exact).unwrap();
    assert_eq!(result.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(result.std_dev.to_bits(), 0.0_f64.to_bits());
    for (p, q) in [
        ([measured(0.25, 0.01); 4], exact),
        (exact, [measured(0.25, 0.01); 4]),
    ] {
        assert!(matches!(
            pauli_channel_diamond_u(1, &p, &q),
            Err(UncertainFailure::Propagation(_))
        ));
    }
    let p = [measured(0.3, 0.01), exact[1], exact[2], exact[3]];
    let result = pauli_channel_diamond_u(1, &p, &exact).unwrap();
    assert!((result.std_dev - 0.01).abs() <= f64::EPSILON);
}

#[test]
fn invalid_inputs_keep_plain_validation_order() {
    let p = [measured(0.2, 0.01); 4];
    let bad = [measured(-0.1, 0.01); 4];
    for (n, a, b) in [
        (0, &p[..], &bad[..]),
        (5, &p[..], &bad[..]),
        (1, &p[..3], &bad[..]),
        (1, &bad[..], &p[..]),
        (1, &p[..], &bad[..]),
        (1, &p[..], &p[..3]),
    ] {
        let av: Vec<_> = a.iter().map(Measured::value).collect();
        let bv: Vec<_> = b.iter().map(Measured::value).collect();
        let error = pauli_channel_diamond(n, &av, &bv).unwrap_err();
        assert_eq!(
            pauli_channel_diamond_u(n, a, b),
            Err(UncertainFailure::Input(error))
        );
    }
}

#[test]
fn probability_limits_warn_and_exact_limit_inputs_do_not() {
    for (value, deviation, warning) in [
        (0.0, 0.01, true),
        (1.0, 0.01, true),
        (0.01, 0.01, true),
        (0.0, 0.0, false),
    ] {
        let p = [measured(value, deviation); 4];
        let q = [measured(0.5, 0.0); 4];
        let result = pauli_channel_diamond_u(1, &p, &q).unwrap();
        assert_eq!(result.warning.is_some(), warning);
        if let Some(w) = result.warning {
            assert_eq!(w.kind, WarningKind::NearLimit);
            assert_eq!(w.input, "p");
        }
    }
    let p = [measured(0.5, 0.0); 4];
    let q = [measured(1.0, 0.01); 4];
    assert_eq!(
        pauli_channel_diamond_u(1, &p, &q)
            .unwrap()
            .warning
            .unwrap()
            .input,
        "q"
    );
    let huge = [measured(0.2, f64::MAX); 4];
    assert!(matches!(
        pauli_channel_diamond_u(1, &huge, &p),
        Err(UncertainFailure::Propagation(_))
    ));
}
