//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_diamond::{
    batch::depolarizing_diamond_batch, discrim::*, norms::*, pauli::*, twirl::*, *,
};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// The values agree to `tolerance` of the larger of the wanted value and 1.
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

fn cx(pairs: &[f64]) -> Vec<Complex<f64>> {
    pairs.chunks(2).map(|p| Complex::new(p[0], p[1])).collect()
}

fn rotation(angle: f64, phase: f64) -> Vec<Complex<f64>> {
    let (c, s) = (libm::cos(angle), libm::sin(angle));
    let (pr, pi) = (libm::cos(phase), libm::sin(phase));
    cx(&[c * pr, c * pi, -s, 0.0, s, 0.0, c * pr, -c * pi])
}

/// A Hermitian 2 by 2 matrix from two diagonal entries and one off-diagonal entry.
fn herm(a: f64, c: f64, re: f64, im: f64) -> Vec<Complex<f64>> {
    cx(&[a, 0.0, re, im, re, -im, c, 0.0])
}

/// A qubit channel from two Kraus operators.
fn choi_of(k: [f64; 8], l: [f64; 8]) -> Vec<Complex<f64>> {
    let kraus = cx(&[k.as_slice(), l.as_slice()].concat());
    let mut out = vec![Complex::zero(); 16];
    choi_from_kraus(2, 2, &kraus, &mut out).unwrap();
    out
}

const TOLERANCE: f64 = 1e-11;

#[test]
fn the_eigenvalues_add_up_to_the_trace_and_ascend() {
    law(
        1,
        [(0.0, 5.0), (0.0, 5.0), (-2.0, 2.0), (-2.0, 2.0)],
        |[a, c, re, im]| {
            let mut v = [0.0; 2];
            hermitian_eigenvalues(2, &herm(a, c, re, im), &mut v).unwrap();
            assert!(v[0] <= v[1]);
            close("trace", v[0] + v[1], a + c, TOLERANCE);
        },
    );
}

#[test]
fn the_square_root_squares_back() {
    law(
        2,
        [(0.5, 3.0), (0.5, 3.0), (-0.3, 0.3), (-0.3, 0.3)],
        |[a, c, re, im]| {
            let m = herm(a, c, re, im);
            let mut r = vec![Complex::zero(); 4];
            psd_sqrt(2, &m, &mut r).unwrap();
            for i in 0..2 {
                for j in 0..2 {
                    let mut s = Complex::zero();
                    for k in 0..2 {
                        s = s + r[i * 2 + k] * r[k * 2 + j];
                    }
                    close("re", s.re, m[i * 2 + j].re, 1e-10);
                    close("im", s.im, m[i * 2 + j].im, 1e-10);
                }
            }
        },
    );
}

#[test]
fn norms_scale_and_are_ordered() {
    law(
        3,
        [(0.0, 5.0), (0.0, 5.0), (-2.0, 2.0), (-2.0, 2.0), (0.1, 9.0)],
        |[a, c, re, im, s]| {
            let m = herm(a, c, re, im);
            let scaled = herm(a * s, c * s, re * s, im * s);
            let t = trace_norm(2, &m).unwrap();
            close("trace norm", trace_norm(2, &scaled).unwrap(), t * s, 1e-10);
            let o = operator_norm(2, &m).unwrap();
            assert!(o <= t * (1.0 + 1e-12) && t <= 2.0 * o * (1.0 + 1e-12));
            close("schatten 1", schatten_norm(2, &m, 1.0).unwrap(), t, 1e-10);
        },
    );
}

#[test]
fn the_fidelity_of_a_state_with_itself_is_one_and_is_symmetric() {
    law(
        4,
        [(0.1, 0.9), (-0.2, 0.2), (-0.2, 0.2), (0.1, 0.9)],
        |[p, re, im, r]| {
            let rho = herm(p, 1.0 - p, re * p * (1.0 - p), im * p * (1.0 - p));
            let sigma = herm(r, 1.0 - r, 0.0, 0.0);
            close("self", state_fidelity(2, &rho, &rho).unwrap(), 1.0, 1e-10);
            close(
                "symmetry",
                state_fidelity(2, &rho, &sigma).unwrap(),
                state_fidelity(2, &sigma, &rho).unwrap(),
                1e-10,
            );
        },
    );
}

#[test]
fn a_unitary_channel_has_a_choi_trace_of_two_and_unitarity_one() {
    law(5, [(0.0, 3.0), (0.0, 6.0)], |[angle, phase]| {
        let mut j = vec![Complex::zero(); 16];
        choi_of_unitary(2, &rotation(angle, phase), &mut j).unwrap();
        close(
            "trace",
            j[0].re + j[5].re + j[10].re + j[15].re,
            2.0,
            TOLERANCE,
        );
        close("unitarity", unitarity(1, &j).unwrap(), 1.0, 1e-10);
        assert!(process_fidelity(2, &j).unwrap() <= 1.0 + 1e-10);
    });
}

#[test]
fn the_bounds_are_ordered_and_a_channel_has_no_distance_to_itself() {
    law(
        6,
        [(0.1, 1.0), (0.1, 1.0), (-0.5, 0.5), (-0.5, 0.5)],
        |[a, b, c, e]| {
            let k = [a, 0.0, c, e, 0.0, 0.0, b, 0.0];
            let l = [c, e, a, 0.0, b, 0.0, 0.0, 0.0];
            let j = choi_of(k, l);
            let bounds = diamond_bounds(2, 2, &j).unwrap();
            assert!(bounds.lower <= bounds.upper * (1.0 + 1e-12));
            let zero = diamond_distance_bounds(2, 2, &j, &j).unwrap();
            assert!(zero.lower.abs() <= 1e-10 && zero.upper.abs() <= 1e-9);
            let half = herm(0.5, 0.5, 0.0, 0.0);
            let at = diamond_lower_at(2, 2, &j, &half).unwrap();
            assert!(at <= bounds.upper * (1.0 + 1e-9));
        },
    );
}

#[test]
fn a_unitary_distance_is_symmetric_zero_for_equal_gates_and_at_most_two() {
    law(
        7,
        [(0.0, 3.0), (0.0, 6.0), (0.0, 3.0), (0.0, 6.0)],
        |[a, b, c, e]| {
            let (u, v) = (rotation(a, b), rotation(c, e));
            let d = unitary_diamond_qubit(&u, &v).unwrap();
            close("symmetry", d, unitary_diamond_qubit(&v, &u).unwrap(), 1e-9);
            assert!((-1e-12..=2.0 + 1e-12).contains(&d));
            assert!(unitary_diamond_qubit(&u, &u).unwrap().abs() <= 1e-7);
            let w = unitary_discrimination_qubit(0.5, &u, &v).unwrap();
            close("success of equal priors", w, 0.5 + d / 4.0, 1e-9);
        },
    );
}

#[test]
fn the_pauli_distance_is_symmetric_and_the_channel_is_close_to_itself() {
    law(
        8,
        [
            (0.6, 0.8),
            (0.0, 0.1),
            (0.0, 0.1),
            (0.6, 0.8),
            (0.0, 0.1),
            (0.0, 0.1),
        ],
        |[a, b, c, e, f, g]| {
            let p = [a, b, c, 1.0 - a - b - c];
            let q = [e, f, g, 1.0 - e - f - g];
            let d = pauli_channel_diamond(1, &p, &q).unwrap();
            close(
                "symmetry",
                d,
                pauli_channel_diamond(1, &q, &p).unwrap(),
                1e-12,
            );
            assert!(pauli_channel_diamond(1, &p, &p).unwrap().abs() <= 1e-12);
            close(
                "weyl form",
                weyl_channel_diamond(2, &p, &q).unwrap(),
                d,
                1e-12,
            );
        },
    );
}

#[test]
fn the_success_of_a_discrimination_is_at_least_the_larger_prior() {
    law(
        9,
        [(0.05, 0.95), (0.0, 0.5), (0.0, 0.5)],
        |[prior, p, q]| {
            let s = depolarizing_discrimination(prior, 2, p, q).unwrap();
            assert!(s >= prior.max(1.0 - prior) - 1e-12 && s <= 1.0 + 1e-12);
            close(
                "equal channels",
                depolarizing_discrimination(prior, 2, p, p).unwrap(),
                prior.max(1.0 - prior),
                1e-12,
            );
        },
    );
}

#[test]
fn the_batch_and_the_single_call_give_the_same_bits() {
    law(10, [(0.0, 1.0), (0.0, 1.0)], |[p, q]| {
        let mut out = [Ok(0.0); 1];
        depolarizing_diamond_batch(2, &[p], &[q], &mut out).unwrap();
        assert_eq!(
            out[0].unwrap().to_bits(),
            depolarizing_diamond(2, p, q).unwrap().to_bits()
        );
    });
}

#[test]
fn the_life_of_phases_grows_with_the_copies() {
    law(11, [(0.1, 1.0), (1.1, 2.0)], |[a, b]| {
        let one = unitary_diamond_copies_from_phases(&[a, b], 1).unwrap();
        close(
            "one copy",
            one,
            unitary_diamond_from_phases(&[a, b]).unwrap(),
            1e-12,
        );
        let two = unitary_diamond_copies_from_phases(&[a, b], 2).unwrap();
        assert!(two >= one - 1e-12);
    });
}
