//! Cross-module channel consistency from Kraus operators to Choi bounds and exact distances.
#[cfg(test)]
mod common;

use ricemath_diamond::twirl::process_fidelity;
use ricemath_diamond::{
    Complex, DiamondBounds, Float, choi_from_kraus, choi_of_unitary, choi_output_trace,
    depolarizing_diamond, diamond_bounds, diamond_distance_bounds, diamond_lower_at,
    diamond_lower_product, pauli_channel_diamond, pauli_twirl, trace_norm,
    unitary_diamond_from_phases, unitary_diamond_qubit,
};

/// Exact row-major I, X, Y, Z entries; tensor digits are most significant first.
fn pauli_entry<T: Float>(n: usize, word: usize, row: usize, col: usize) -> Complex<T> {
    let (z, o) = (Complex::zero(), Complex::one());
    let i = Complex::new(T::ZERO, T::ONE);
    let matrices = [[o, z, z, o], [z, o, o, z], [z, -i, i, z], [o, z, z, -o]];
    (0..n).fold(o, |v, bit| {
        let digit = (word >> (2 * bit)) & 3;
        let entry = ((row >> bit) & 1) * 2 + ((col >> bit) & 1);
        v * matrices[digit][entry]
    })
}

fn pauli_choi<T: Float>(n: usize, weights: &[T]) -> Vec<Complex<T>> {
    let d = 1 << n;
    let mut kraus = Vec::new();
    for (word, &p) in weights.iter().enumerate() {
        for row in 0..d {
            for col in 0..d {
                kraus.push(pauli_entry(n, word, row, col).scale(p.sqrt()));
            }
        }
    }
    let mut j = vec![Complex::zero(); d * d * d * d];
    choi_from_kraus(d, d, &kraus, &mut j).unwrap();
    j
}

/// Dense unequal mixtures, identical channels, and disjoint pure Pauli channels.
fn channel_pairs<T: Float>(n: usize) -> Vec<(Vec<T>, Vec<T>)> {
    let count = 1 << (2 * n);
    let mut p = vec![T::ONE / T::from_usize(2 * count); count];
    let mut q = vec![T::ONE / T::from_usize(4 * count); count];
    p[0] = p[0] + T::from_f64(0.25);
    p[count - 1] = p[count - 1] + T::from_f64(0.25);
    q[1] = q[1] + T::HALF;
    q[count / 2] = q[count / 2] + T::from_f64(0.25);
    let mut id = vec![T::ZERO; count];
    let mut pure = id.clone();
    id[0] = T::ONE;
    pure[count - 2] = T::ONE;
    vec![(p.clone(), q), (p.clone(), p), (id, pure)]
}

fn assert_meet<T: Float>(b: DiamondBounds<T>, exact: T, context: &str) {
    // 32 eps covers Kraus square-root rounding and the two eigendecompositions.
    for (name, got) in [("lower", b.lower), ("upper", b.upper)] {
        assert!(
            common::close(got, exact, 32.0),
            "{context} {name}: {got} expected {exact}"
        );
    }
    assert!(common::close(b.lower, b.upper, 32.0), "{context}: {b:?}");
}

fn pauli_distances<T: Float>() {
    for n in [1, 2] {
        let d = 1 << n;
        for (p, q) in channel_pairs::<T>(n) {
            let (j, k) = (pauli_choi(n, &p), pauli_choi(n, &q));
            let exact = pauli_channel_diamond(n, &p, &q).unwrap();
            let b = diamond_distance_bounds(d, d, &j, &k).unwrap();
            assert_meet(b, exact, &format!("Pauli n={n} p={p:?} q={q:?}"));
        }
    }
}

/// Given Pauli Kraus mixtures, when bounded through Choi matrices, then both bounds are exact.
#[test]
fn pauli_kraus_bounds_meet_exact_distance() {
    pauli_distances::<f64>();
    pauli_distances::<f32>();
}

fn channel_invariants<T: Float>() {
    for n in [1, 2] {
        let d = 1 << n;
        for (p, q) in channel_pairs::<T>(n) {
            for weights in [p, q] {
                let j = pauli_choi(n, &weights);
                let mut twirled = vec![T::ZERO; d * d];
                pauli_twirl(n, &j, &mut twirled).unwrap();
                for (word, (&got, &want)) in twirled.iter().zip(&weights).enumerate() {
                    assert!(
                        common::close(got, want, 8.0),
                        "n={n} word={word}: {got} {want}"
                    );
                }
                let f = process_fidelity(d, &j).unwrap();
                assert!(common::close(f, weights[0], 8.0), "n={n}: {f} {weights:?}");
                let mut trace = vec![Complex::zero(); d * d];
                choi_output_trace(d, d, &j, &mut trace).unwrap();
                for (index, entry) in trace.iter().enumerate() {
                    let want = if index / d == index % d {
                        T::ONE
                    } else {
                        T::ZERO
                    };
                    assert!(
                        common::close(entry.re, want, 8.0),
                        "n={n} trace[{index}]={entry:?}"
                    );
                    assert!(common::close(entry.im, T::ZERO, 8.0));
                }
            }
        }
    }
}

/// Given the same Kraus channels, when twirled and traced, then weights, fidelity and TP agree.
#[test]
fn kraus_twirl_process_fidelity_and_output_trace_agree() {
    channel_invariants::<f64>();
    channel_invariants::<f32>();
}

fn difference<T: Float>(j: &[Complex<T>], k: &[Complex<T>]) -> Vec<Complex<T>> {
    j.iter().zip(k).map(|(&a, &b)| a - b).collect()
}

fn witnesses<T: Float>() {
    for n in [1, 2] {
        let d = 1 << n;
        for (p, q) in channel_pairs::<T>(n) {
            let j = difference(&pauli_choi(n, &p), &pauli_choi(n, &q));
            let b = diamond_bounds(d, d, &j).unwrap();
            let mut sigma = vec![Complex::zero(); d * d];
            for i in 0..d {
                sigma[i * d + i] = Complex::real(T::ONE / T::from_usize(d));
            }
            let lower = diamond_lower_at(d, d, &j, &sigma).unwrap();
            assert!(common::close(lower, b.lower, 16.0), "n={n}: {lower} {b:?}");
            for i in 0..d {
                let mut ket = vec![Complex::zero(); d];
                ket[i] = Complex::one();
                let product = diamond_lower_product(d, d, &j, &ket).unwrap();
                assert!(product >= T::ZERO);
                assert!(
                    common::within(
                        (product - b.upper).to_f64().max(0.0),
                        32.0 * common::eps::<T>()
                    ),
                    "n={n} basis={i}: {product} {b:?}"
                );
            }
        }
    }
}

/// Given channel differences, when evaluated at I/d and basis kets, then witnesses respect bounds.
#[test]
fn kraus_difference_witnesses_respect_bounds() {
    witnesses::<f64>();
    witnesses::<f32>();
}

/// Exact diagonal entries drawn from the fourth roots of unity.
fn diagonal_unitary<T: Float>(turns: &[usize]) -> Vec<Complex<T>> {
    let roots = [
        Complex::one(),
        Complex::new(T::ZERO, T::ONE),
        -Complex::one(),
        Complex::new(T::ZERO, -T::ONE),
    ];
    let d = turns.len();
    let mut u = vec![Complex::zero(); d * d];
    for (i, &turn) in turns.iter().enumerate() {
        u[i * d + i] = roots[turn % 4];
    }
    u
}

fn unitary_distances<T: Float>() {
    for d in [2, 4] {
        // Zero, a global phase, a short arc, an antipodal pair, and (d=4) a full circle.
        for relative in [
            vec![0; d],
            vec![1; d],
            (0..d).map(|i| usize::from(i == d - 1)).collect(),
            (0..d).map(|i| 2 * (i % 2)).collect(),
            (0..d).collect(),
        ] {
            let base: Vec<_> = (0..d).map(|i| i % 4).collect();
            let shifted: Vec<_> = base.iter().zip(&relative).map(|(a, b)| a + b).collect();
            let (u, v) = (diagonal_unitary::<T>(&base), diagonal_unitary(&shifted));
            let mut j = vec![Complex::zero(); d * d * d * d];
            let mut k = j.clone();
            choi_of_unitary(d, &u, &mut j).unwrap();
            choi_of_unitary(d, &v, &mut k).unwrap();
            let phases: Vec<_> = relative
                .iter()
                .map(|&r| T::from_usize(r) * T::from_f64(core::f64::consts::FRAC_PI_2))
                .collect();
            let exact = unitary_diamond_from_phases(&phases).unwrap();
            let b = diamond_distance_bounds(d, d, &j, &k).unwrap();
            let violation = (b.lower - exact).max(exact - b.upper).max(T::ZERO);
            assert!(
                common::within(violation.to_f64(), 32.0 * common::eps::<T>()),
                "d={d} relative={relative:?}: {b:?}, exact={exact}"
            );
            if d == 2 {
                let qubit = unitary_diamond_qubit(&u, &v).unwrap();
                assert!(
                    common::close(qubit, exact, 8.0),
                    "{relative:?}: {qubit} {exact}"
                );
            }
        }
    }
}

/// Given exact diagonal unitaries, when converted to Choi bounds, then exact phase distances lie inside.
#[test]
fn unitary_choi_bounds_bracket_exact_distances() {
    unitary_distances::<f64>();
    unitary_distances::<f32>();
}

fn depolarizing_weights<T: Float>(d: usize, mixing: T) -> Vec<T> {
    let mut p = vec![mixing / T::from_usize(d * d); d * d];
    p[0] = p[0] + (T::ONE - mixing);
    p
}

fn depolarizing_distances<T: Float>() {
    for n in [1, 2] {
        let d = 1 << n;
        for (p, q) in [(0.0, 1.0), (0.25, 0.75), (0.5, 0.5), (1.0, 0.0)] {
            let (p, q) = (T::from_f64(p), T::from_f64(q));
            let j = pauli_choi(n, &depolarizing_weights(d, p));
            let k = pauli_choi(n, &depolarizing_weights(d, q));
            let b = diamond_distance_bounds(d, d, &j, &k).unwrap();
            let exact = depolarizing_diamond(d, p, q).unwrap();
            assert_meet(b, exact, &format!("depolarizing d={d} p={p} q={q}"));
        }
    }
}

/// Given depolarizing Pauli weights, when bounded through Kraus/Choi, then both bounds meet the formula.
#[test]
fn depolarizing_kraus_bounds_meet_exact_distance() {
    depolarizing_distances::<f64>();
    depolarizing_distances::<f32>();
}

fn homogeneity<T: Float>() {
    for n in [1, 2] {
        let d = 1 << n;
        for (p, q) in channel_pairs::<T>(n) {
            let j = difference(&pauli_choi(n, &p), &pauli_choi(n, &q));
            let norm = trace_norm(d * d, &j).unwrap();
            let b = diamond_bounds(d, d, &j).unwrap();
            assert!(common::close(norm / T::from_usize(d), b.lower, 8.0));
            for exponent in [-12, -4, 0, 4, 12] {
                let scale = T::from_f64(2.0_f64.powi(exponent));
                let scaled: Vec<_> = j.iter().map(|z| z.scale(scale)).collect();
                let scaled_norm = trace_norm(d * d, &scaled).unwrap();
                let scaled_bounds = diamond_bounds(d, d, &scaled).unwrap();
                // Divide back to avoid an absolute epsilon floor hiding errors at small scales.
                for (got, want) in [
                    (scaled_norm, norm),
                    (scaled_bounds.lower, b.lower),
                    (scaled_bounds.upper, b.upper),
                ] {
                    assert!(
                        common::close(got / scale, want, 8.0),
                        "n={n} k={exponent}: {got} / {scale}, expected {want}"
                    );
                }
            }
        }
    }
}

/// Given a channel Choi difference, when scaled by powers of two, then norms and bounds scale together.
#[test]
fn kraus_choi_trace_norm_and_bounds_are_homogeneous() {
    homogeneity::<f64>();
    homogeneity::<f32>();
}
