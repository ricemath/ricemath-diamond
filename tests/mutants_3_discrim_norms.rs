//! Tests that kill the mutants of `src/discrim.rs`, `src/norms.rs`, `src/pauli.rs`,
//! `src/unitary.rs` and `src/witness.rs` not caught before.

#[cfg(test)]
mod common;

use ricemath_diamond::discrim::{
    copies_for_perfect_discrimination, unitary_diamond_copies_from_phases,
};
use ricemath_diamond::norms::{helstrom_success, state_fidelity};
use ricemath_diamond::pauli::weyl_channel_choi;
use ricemath_diamond::{
    Complex, Error, diamond_lower_at, diamond_lower_product, unitary_diamond_from_phases,
};

fn re(v: f64) -> Complex<f64> {
    Complex::real(v)
}

/// Both arc routines (`half_arc_sine` and `copies_arc` with one copy) must give the same value.
fn both_arcs(phases: &[f64]) -> [f64; 2] {
    [
        unitary_diamond_from_phases(phases).unwrap(),
        unitary_diamond_copies_from_phases(phases, 1).unwrap(),
    ]
}

#[test]
fn perfect_discrimination_accepts_the_u32_max_limit() {
    // Find an arc `a` with `u32::MAX * a == pi` exactly in f64 (a step of one ulp at a time).
    let pi = core::f64::consts::PI;
    let base = pi / f64::from(u32::MAX);
    let mut found = None;
    for step in 0..16_u64 {
        for a in [
            f64::from_bits(base.to_bits() + step),
            f64::from_bits(base.to_bits() - step),
        ] {
            if (f64::from(u32::MAX) * a).to_bits() == pi.to_bits() {
                found = Some(a);
            }
        }
    }
    let a = found.unwrap();
    assert_eq!(copies_for_perfect_discrimination(&[0.0, a]), Ok(u32::MAX));
}

#[test]
fn arc_of_a_phase_just_below_zero_wraps_to_zero() {
    // -1e-20 reduces to 2 pi in floats, so it is the point 0; the arc to 0.1 is 0.1.
    let want = 2.0 * (0.05_f64).sin();
    for got in both_arcs(&[-1.0e-20, 0.1]) {
        assert!((got - want).abs() < 5.0e-17, "got {got}, want {want}");
    }
}

#[test]
fn arc_of_a_phase_reduced_to_a_negative_value_is_zero() {
    // This exactly represented phase reduces below zero through floating-point cancellation.
    let theta = 17.0e15;
    let want = 2.0 * (0.5_f64).sin();
    for got in both_arcs(&[theta, 1.0]) {
        assert!((got - want).abs() < 5.0e-16, "got {got}, want {want}");
    }
}

#[test]
fn arc_of_two_phases_uses_the_wrap_gap_when_it_is_the_largest() {
    // Phases 0 and 3: the gaps are 3 and 2 pi - 3; the arc is 3.
    let want = 2.0 * (1.5_f64).sin();
    for got in both_arcs(&[0.0, 3.0]) {
        assert!((got - want).abs() < 5.0e-16, "got {got}, want {want}");
    }
}

#[test]
fn arc_of_phases_with_a_gap_inside_uses_that_gap() {
    // Sorted points 0, 0.1, 3.5: the gaps are 0.1, 3.4 and 2 pi - 3.5 = 2.78. The largest is 3.4,
    // so the arc that holds all three is 2 pi - 3.4.
    let tau = core::f64::consts::TAU;
    let want = 2.0 * ((tau - 3.4) / 2.0).sin();
    for got in both_arcs(&[0.1, 3.5, 0.0]) {
        assert!((got - want).abs() < 5.0e-16, "got {got}, want {want}");
    }
}

#[test]
fn helstrom_of_equal_states_with_equal_prior_is_one_half() {
    let got = helstrom_success(1, 0.5, &[re(1.0)], &[re(1.0)]).unwrap();
    assert_eq!(got.to_bits(), 0.5_f64.to_bits());
}

#[test]
fn state_fidelity_accepts_trace_exactly_at_the_tolerance() {
    let tol = 1.0 / 4096.0;
    for x in [1.0 + tol, 1.0 - tol] {
        assert!(state_fidelity(1, &[re(x)], &[re(x)]).is_ok());
    }
    assert!(matches!(
        state_fidelity(1, &[re(1.0 + 2.0 * 1.0 / 4096.0)], &[re(1.0)]),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn state_fidelity_accepts_rho_eigenvalue_exactly_at_minus_cutoff() {
    // d = 2, top = 1: the cutoff is 16 eps.
    let c = 16.0 * f64::EPSILON;
    let z = re(0.0);
    let rho = [re(1.0), z, z, re(-c)];
    let sigma = [re(1.0), z, z, z];
    assert!(state_fidelity(2, &rho, &sigma).is_ok());
}

#[test]
fn state_fidelity_accepts_sigma_eigenvalue_exactly_at_minus_cutoff() {
    // rho = I / 4 (d = 4): sqrt(rho) = I / 2, so the middle matrix is sigma / 4 with top 1 / 4
    // and cutoff 32 eps / 4 = 8 eps.
    let z = re(0.0);
    let mut rho = [z; 16];
    let mut sigma = [z; 16];
    for k in 0..4 {
        rho[k * 5] = re(0.25);
    }
    sigma[0] = re(1.0);
    sigma[15] = re(-32.0 * f64::EPSILON);
    let got = state_fidelity(4, &rho, &sigma).unwrap();
    assert_eq!(got.to_bits(), 0.25_f64.to_bits());
}

#[test]
fn weyl_choi_needs_exactly_d_to_the_fourth_entries() {
    for d in 2..=4_usize {
        let p = [0.0_f64; 16];
        let need = d * d * d * d;
        let mut out = [Complex::zero(); 256];
        let (short, _) = out.split_at_mut(need - 1);
        assert!(matches!(
            weyl_channel_choi(d, &p[..d * d], short),
            Err(Error::InvalidInput { .. })
        ));
        let (exact, _) = out.split_at_mut(need);
        assert!(weyl_channel_choi(d, &p[..d * d], exact).is_ok());
    }
}

/// Eigenvalues -0.3, 0.1 and 0.7 of a diagonal matrix: the sum of absolute values runs in
/// ascending eigenvalue order, `(0.3 + 0.1) + 0.7`. The negated matrix would sum `(0.7 + 0.1) + 0.3`.
#[test]
fn witness_sums_eigenvalues_in_ascending_order() {
    let z = re(0.0);
    let j = [re(0.1), z, z, z, re(-0.3), z, z, z, re(0.7)];
    let want = (0.3_f64 + 0.1) + 0.7;
    assert_ne!(want.to_bits(), ((0.7_f64 + 0.1) + 0.3).to_bits());
    let at = diamond_lower_at(1, 3, &j, &[re(1.0)]).unwrap();
    assert_eq!(at.to_bits(), want.to_bits());
    let product = diamond_lower_product(1, 3, &j, &[re(1.0)]).unwrap();
    assert_eq!(product.to_bits(), want.to_bits());
}

#[test]
fn fidelity_f32_accepts_exact_cutoff_and_trace_boundaries() {
    let z = Complex::real(0.0_f32);
    let c = 16.0 * f32::EPSILON;
    let rho = [Complex::real(1.0), z, z, Complex::real(-c)];
    let pure = [Complex::real(1.0), z, z, z];
    assert_eq!(
        state_fidelity(2, &rho, &pure).unwrap().to_bits(),
        1.0_f32.to_bits()
    );
    let below = f32::from_bits(c.to_bits() + 1);
    let invalid = [Complex::real(1.0), z, z, Complex::real(-below)];
    assert!(matches!(
        state_fidelity(2, &invalid, &pure),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    let tol = 1.0_f32 / 4096.0;
    for x in [1.0 + tol, 1.0 - tol] {
        let state = [Complex::real(x)];
        assert!(state_fidelity(1, &state, &state).is_ok());
        let outside = if x > 1.0 {
            f32::from_bits(x.to_bits() + 1)
        } else {
            f32::from_bits(x.to_bits() - 1)
        };
        assert!(matches!(
            state_fidelity(1, &[Complex::real(1.0)], &[Complex::real(outside)]),
            Err(Error::InvalidInput { name: "sigma", .. })
        ));
    }
}

#[test]
fn fidelity_f64_rejects_one_ulp_beyond_each_negative_cutoff() {
    let z = re(0.0);
    let cutoff = 16.0 * f64::EPSILON;
    let below = f64::from_bits(cutoff.to_bits() + 1);
    let invalid_rho = [re(1.0), z, z, re(-below)];
    let pure = [re(1.0), z, z, z];
    assert!(matches!(
        state_fidelity(2, &invalid_rho, &pure),
        Err(Error::InvalidInput { name: "rho", .. })
    ));

    // Multiplication by rho = I/4 scales sigma and its cutoff by the same exact power of two.
    let mut rho = [z; 16];
    let mut sigma = [z; 16];
    for k in 0..4 {
        rho[k * 5] = re(0.25);
    }
    sigma[0] = re(1.0);
    let cutoff = 32.0 * f64::EPSILON;
    sigma[15] = re(-f64::from_bits(cutoff.to_bits() + 1));
    assert!(matches!(
        state_fidelity(4, &rho, &sigma),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}

#[test]
fn fidelity_f32_checks_both_sides_of_the_middle_matrix_cutoff() {
    let z = Complex::real(0.0_f32);
    let mut rho = [z; 16];
    let mut sigma = [z; 16];
    for k in 0..4 {
        rho[k * 5] = Complex::real(0.25);
    }
    sigma[0] = Complex::real(1.0);
    let cutoff = 32.0 * f32::EPSILON;
    sigma[15] = Complex::real(-cutoff);
    assert_eq!(
        state_fidelity(4, &rho, &sigma).unwrap().to_bits(),
        0.25_f32.to_bits()
    );
    sigma[15] = Complex::real(-f32::from_bits(cutoff.to_bits() + 1));
    assert!(matches!(
        state_fidelity(4, &rho, &sigma),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}

#[test]
fn shifting_a_short_arc_preserves_its_distance() {
    // Both pairs have the same exact one-radian separation and hence the same channel distance.
    let want = 2.0 * (0.5_f64).sin();
    for phases in [[0.0, 1.0], [3.0, 4.0]] {
        for got in both_arcs(&phases) {
            assert!((got - want).abs() < 5.0e-16, "got {got}, want {want}");
        }
    }
}

#[test]
fn helstrom_distinguishes_orthogonal_states_at_maximum_dimension() {
    let z = re(0.0);
    let d = ricemath_diamond::MAX_DIM;
    let mut rho = [z; ricemath_diamond::MAX_DIM * ricemath_diamond::MAX_DIM];
    let mut sigma = rho;
    rho[d * d - 1] = re(1.0);
    sigma[0] = re(1.0);
    // A measurement in the computational basis distinguishes these states with certainty.
    for prior in [0.25, 0.5, 0.75] {
        let got = helstrom_success(d, prior, &rho, &sigma).unwrap();
        assert_eq!(got.to_bits(), 1.0_f64.to_bits());
    }
}
