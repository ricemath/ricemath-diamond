//! Boundary checks for the discrim, unitary, pauli and norms modules (row 9).

use ricemath_diamond::discrim::{
    copies_for_perfect_discrimination, unitary_diamond_copies_from_phases,
};
use ricemath_diamond::pauli::weyl_channel_choi;
use ricemath_diamond::{Complex, unitary_diamond_from_phases};

/// Given equal phases, when the arc is computed, then the distance is exactly zero.
#[test]
fn equal_phases_give_zero_distance() {
    for phases in [[0.5_f64, 0.5], [-1.0, -1.0]] {
        assert_eq!(unitary_diamond_from_phases(&phases).unwrap().to_bits(), 0);
        assert_eq!(
            unitary_diamond_copies_from_phases(&phases, 1)
                .unwrap()
                .to_bits(),
            0
        );
    }
}

/// Given phases 0 and pi, when copies are asked, then one copy is enough.
#[test]
fn opposite_phases_need_one_copy() {
    let pi = core::f64::consts::PI;
    assert_eq!(copies_for_perfect_discrimination(&[0.0, pi]), Ok(1));
}

/// Given a Weyl channel with all weight on x = 1, z = 0 for d = 3, when the Choi matrix is
/// built, then entry (row, col) is 1 exactly where `a - i` and `b - j` agree modulo 3 and equal 1.
#[test]
fn weyl_choi_d3_shift_pattern() {
    let d = 3;
    let mut p = [0.0_f64; 9];
    p[d] = 1.0; // x = 1, z = 0
    let mut out = [Complex::zero(); 81];
    weyl_channel_choi(d, &p, &mut out).unwrap();
    for row in 0..9 {
        for col in 0..9 {
            let (i, a) = (row / d, row % d);
            let (j, b) = (col / d, col % d);
            let hit = (a + d - i) % d == 1 && (b + d - j) % d == 1;
            let want: f64 = if hit { 1.0 } else { 0.0 };
            let e = out[row * 9 + col];
            assert_eq!(e.re.to_bits(), want.to_bits(), "re {row},{col}");
            assert_eq!(e.im.to_bits(), 0.0_f64.to_bits(), "im {row},{col}");
        }
    }
}
