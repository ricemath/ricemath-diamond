//! Boundary checks that support the equivalence analysis of the last mutants of the discrim,
//! unitary, pauli, norms, choi and complex modules.

use ricemath_diamond::discrim::unitary_diamond_copies_from_phases;
use ricemath_diamond::unitary_diamond_from_phases;

/// Given three phases where an inner gap equals the wrap gap bit for bit, when the distance is
/// computed, then both arc routines give exactly 2: such a tie means the arc is at least pi.
#[test]
fn tied_largest_gaps_give_the_clamped_distance() {
    // For each triple, `(a + tau) - c`-style wrap gap and `c - a` are the same f64 value.
    for phases in [
        [
            0.040_309_273_233_720_36_f64,
            0.066_240_367_335_623_77,
            3.194_867_473_874_465_3,
        ],
        [
            0.068_628_666_381_135_8,
            0.429_268_808_654_967_4,
            3.390_541_391_107_844_6,
        ],
    ] {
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
    }
}
