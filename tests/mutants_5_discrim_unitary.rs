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

#[test]
fn phase_searches_terminate() {
    use core::time::Duration;
    use std::sync::mpsc::{RecvTimeoutError, channel};

    // A worker thread lets the test stop waiting on a nonprogressing mutated loop without hanging
    // the test suite. A thread, not a re-executed child process, keeps the test independent of how
    // the platform starts a test binary (an emulated target cannot always re-execute itself).
    let (tx, rx) = channel();
    let worker = std::thread::spawn(move || {
        // Descending phases exercise both insertion sorts; one-radian separation needs four copies.
        let copies = [
            copies_for_perfect_discrimination(&[1.0_f64, 0.0]),
            copies_for_perfect_discrimination(&[0.0_f64, 2.0]),
        ];
        let distances = [
            unitary_diamond_from_phases(&[1.0_f64, 0.0]).unwrap(),
            unitary_diamond_copies_from_phases(&[1.0_f64, 0.0], 1).unwrap(),
        ];
        // The receiver is gone only after a timeout panic; nothing is left to report then.
        let _ = tx.send((copies, distances));
    });
    let (copies, distances) = match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => {
            panic!("phase search did not terminate within two seconds")
        }
        Err(RecvTimeoutError::Disconnected) => {
            // The worker dropped the sender without a result, so it panicked; show that panic.
            match worker.join() {
                Err(payload) => std::panic::resume_unwind(payload),
                Ok(()) => panic!("phase search worker ended without a result"),
            }
        }
    };
    assert_eq!(copies, [Ok(4), Ok(2)]);
    let want = 2.0 * Float::sin(0.5_f64);
    for got in distances {
        assert!((got - want).abs() <= f64::EPSILON);
    }
}

#[test]
fn kraus_sum_preserves_exact_entries_and_output_tail() {
    // The two projectors map computational basis states to themselves with weights 4 and 9.
    let z = Complex::real(0.0_f64);
    let kraus = [Complex::real(2.0), z, z, z, z, z, z, Complex::real(3.0)];
    let tail = Complex::new(7.0, -8.0);
    let mut out = [tail; 17];
    ricemath_diamond::choi_from_kraus(2, 2, &kraus, &mut out).unwrap();
    for (k, entry) in out.iter().take(16).enumerate() {
        let want: f64 = match k {
            0 => 4.0,
            15 => 9.0,
            _ => 0.0,
        };
        assert_eq!(entry.re.to_bits(), want.to_bits());
        assert_eq!(entry.im.to_bits(), 0.0_f64.to_bits());
    }
    assert_eq!(out[16].re.to_bits(), tail.re.to_bits());
    assert_eq!(out[16].im.to_bits(), tail.im.to_bits());
}

#[test]
fn fidelity_of_complex_pure_states_obeys_orthogonality() {
    // Projectors onto (|0> +/- i|1>)/sqrt(2) are orthogonal pure states.
    let h = Complex::real(0.5_f64);
    let i = Complex::new(0.0, 0.5);
    let rho = [h, -i, i, h];
    let sigma = [h, i, -i, h];
    let same = ricemath_diamond::norms::state_fidelity(2, &rho, &rho).unwrap();
    let orthogonal = ricemath_diamond::norms::state_fidelity(2, &rho, &sigma).unwrap();
    assert!((same - 1.0).abs() <= 16.0 * f64::EPSILON);
    assert!(orthogonal.abs() <= 16.0 * f64::EPSILON);
}
