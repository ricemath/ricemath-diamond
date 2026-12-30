//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! Not here (C only, no Rust function): `error_kind`, `error_kind_name`, `version`.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_diamond::{discrim::*, norms::*, pauli::*, twirl::*, *};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn cx(pairs: &[f64]) -> Vec<Complex<f64>> {
    pairs.chunks(2).map(|p| Complex::new(p[0], p[1])).collect()
}

fn rotation(angle: f64, phase: f64) -> Vec<Complex<f64>> {
    let (c, s) = (libm::cos(angle), libm::sin(angle));
    let (pr, pi) = (libm::cos(phase), libm::sin(phase));
    cx(&[c * pr, c * pi, -s, 0.0, s, 0.0, c * pr, -c * pi])
}

fn kraus(a: f64, b: f64, c: f64, e: f64) -> Vec<Complex<f64>> {
    let mut k = cx(&[
        0.9137, 0.0213, 0.0411, -0.0302, 0.0197, 0.0653, 0.8419, -0.0127, 0.2913, 0.1021, 0.3307,
        0.0114, -0.1209, 0.2218, 0.3845, 0.0731,
    ]);
    k[0].re = a;
    k[1].im = b;
    k[2].re = c;
    k[3].re = e;
    k
}

fn kgood() -> [f64; 4] {
    [0.9137, -0.0302, 0.0197, 0.8419]
}

fn good_kraus() -> Vec<Complex<f64>> {
    kraus(0.9137, -0.0302, 0.0197, 0.8419)
}

/// A Choi matrix of 4 by 4 entries; the four numbers are in four places that keep it Hermitian.
fn jm(a: f64, b: f64, c: f64, e: f64) -> Vec<Complex<f64>> {
    let mut j = vec![Complex::zero(); 16];
    choi_from_kraus(2, 2, &good_kraus(), &mut j).unwrap();
    j[0].re = a;
    j[15].re = b;
    j[1] = Complex::new(c, e);
    j[4] = Complex::new(c, -e);
    j
}

fn jgood() -> [f64; 4] {
    let mut base = vec![Complex::zero(); 16];
    choi_from_kraus(2, 2, &good_kraus(), &mut base).unwrap();
    [base[0].re, base[15].re, base[1].re, base[1].im]
}

fn h(a: f64, b: f64, c: f64, e: f64) -> Vec<Complex<f64>> {
    cx(&[a, 0.0, b, e, b, -e, c, 0.0])
}

const HGOOD: [f64; 4] = [0.6731, 0.1319, 0.3269, 0.0877];
const SGOOD: [f64; 4] = [0.4417, -0.0713, 0.5583, 0.1931];
const NORM: f64 = 0.948_683_298_050_513_8;
const P: [f64; 4] = [0.8123, 0.0713, 0.0561, 0.0603];
const Q: [f64; 4] = [0.7211, 0.1109, 0.0937, 0.0743];
const PHASES: [f64; 3] = [0.3171, 1.1207, 2.2713];
const RGOOD: [f64; 3] = [0.9113, 0.7219, 0.8123];

fn zeros(n: usize) -> Vec<Complex<f64>> {
    vec![Complex::zero(); n]
}

#[test]
fn channels_and_choi_matrices() {
    sweeps! {
        average_gate_fidelity(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => average_gate_fidelity(2, &jm(a, b, c, e));
        choi_from_kraus(a = kgood()[0], b = kgood()[1], c = kgood()[2], e = kgood()[3]) => {
            let mut out = zeros(16);
            choi_from_kraus(2, 2, &kraus(a, b, c, e), &mut out).map(|()| out)
        };
        choi_of_unitary(a = 0.613, b = 0.287) => {
            let mut out = zeros(16);
            choi_of_unitary(2, &rotation(a, b), &mut out).map(|()| out)
        };
        choi_output_trace(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => {
            let mut out = zeros(4);
            choi_output_trace(2, 2, &jm(a, b, c, e), &mut out).map(|()| out)
        };
        diamond_bounds(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => diamond_bounds(2, 2, &jm(a, b, c, e));
        diamond_distance_bounds(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => diamond_distance_bounds(2, 2, &jm(a, b, c, e), &jm(jgood()[0], jgood()[1], 0.0, 0.0));
        diamond_lower_at(a = SGOOD[0], b = SGOOD[1], c = SGOOD[2], e = SGOOD[3]) => diamond_lower_at(2, 2, &jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]), &h(a, b, c, e));
        diamond_lower_at_choi(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => diamond_lower_at(2, 2, &jm(a, b, c, e), &h(0.5, 0.0, 0.5, 0.0));
        diamond_lower_product_ket(a = 0.6 / NORM, b = 0.1 / NORM, c = 0.7 / NORM, e = 0.2 / NORM) => {
            diamond_lower_product(2, 2, &jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]), &cx(&[a, b, c, e]))
        };
        pauli_transfer_matrix(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => {
            let mut out = [0.0; 16];
            pauli_transfer_matrix(1, &jm(a, b, c, e), &mut out).map(|()| out)
        };
        pauli_twirl(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => {
            let mut out = [0.0; 4];
            pauli_twirl(1, &jm(a, b, c, e), &mut out).map(|()| out)
        };
        process_fidelity(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => process_fidelity(2, &jm(a, b, c, e));
        unitarity(a = jgood()[0], b = jgood()[1], c = jgood()[2], e = jgood()[3]) => unitarity(1, &jm(a, b, c, e));
    }
}

#[test]
fn norms_and_eigenvalues() {
    sweeps! {
        hermitian_eigenvalues(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => {
            let mut out = [0.0; 2];
            hermitian_eigenvalues(2, &h(a, b, c, e), &mut out).map(|()| out)
        };
        hermitian_eigen(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => {
            let mut values = [0.0; 2];
            let mut vectors = zeros(4);
            hermitian_eigen(2, &h(a, b, c, e), &mut values, &mut vectors).map(|()| (values, vectors))
        };
        psd_sqrt(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => {
            let mut out = zeros(4);
            psd_sqrt(2, &h(a, b, c, e), &mut out).map(|()| out)
        };
        operator_norm(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => operator_norm(2, &h(a, b, c, e));
        trace_norm(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => trace_norm(2, &h(a, b, c, e));
        schatten_norm(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3], p = 2.5) => schatten_norm(2, &h(a, b, c, e), p);
        helstrom_success(prior = 0.4137, a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => helstrom_success(2, prior, &h(a, b, c, e), &h(SGOOD[0], SGOOD[1], SGOOD[2], SGOOD[3]));
        helstrom_success_sigma(prior = 0.4137, a = SGOOD[0], b = SGOOD[1], c = SGOOD[2], e = SGOOD[3]) => helstrom_success(2, prior, &h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]), &h(a, b, c, e));
        state_fidelity(a = HGOOD[0], b = HGOOD[1], c = HGOOD[2], e = HGOOD[3]) => state_fidelity(2, &h(a, b, c, e), &h(SGOOD[0], SGOOD[1], SGOOD[2], SGOOD[3]));
        state_fidelity_sigma(a = SGOOD[0], b = SGOOD[1], c = SGOOD[2], e = SGOOD[3]) => state_fidelity(2, &h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]), &h(a, b, c, e));
    }
}

#[test]
fn pauli_and_depolarizing_channels() {
    sweeps! {
        pauli_channel_diamond(a = P[0], b = P[1], c = P[2], e = P[3]) => pauli_channel_diamond(1, &[a, b, c, e], &Q);
        pauli_channel_diamond_q(a = Q[0], b = Q[1], c = Q[2], e = Q[3]) => pauli_channel_diamond(1, &P, &[a, b, c, e]);
        pauli_channel_discrimination(prior = 0.4137, a = P[0], b = P[1], c = P[2], e = P[3]) => pauli_channel_discrimination(prior, 1, &[a, b, c, e], &Q);
        pauli_diagonal_diamond(a = 1.0, b = RGOOD[0], c = RGOOD[1], e = RGOOD[2]) => pauli_diagonal_diamond(1, &[a, b, c, e]);
        qubit_ptm_diamond(a = RGOOD[0], b = RGOOD[1], c = RGOOD[2], e = 0.8713, f = 0.7919, g = 0.7523) => qubit_ptm_diamond(&[a, b, c], &[e, f, g]);
        qubit_ptm_discrimination(prior = 0.4137, a = RGOOD[0], b = RGOOD[1], c = RGOOD[2], e = 0.8713, f = 0.7919, g = 0.7523) => qubit_ptm_discrimination(prior, &[a, b, c], &[e, f, g]);
        dephasing_diamond(p = 0.3173, q = 0.1127) => dephasing_diamond(2, p, q);
        depolarizing_diamond(p = 0.3173, q = 0.1127) => depolarizing_diamond(2, p, q);
        depolarizing_discrimination(prior = 0.4137, p = 0.3173, q = 0.1127) => depolarizing_discrimination(prior, 2, p, q);
        weyl_channel_diamond(a = P[0], b = P[1], c = P[2], e = P[3]) => weyl_channel_diamond(2, &[a, b, c, e], &Q);
        weyl_channel_choi(a = P[0], b = P[1], c = P[2], e = P[3]) => {
            let mut out = zeros(16);
            weyl_channel_choi(2, &[a, b, c, e], &mut out).map(|()| out)
        };
    }
}

#[test]
fn unitary_channels() {
    sweeps! {
        unitary_diamond_from_phases(a = PHASES[0], b = PHASES[1], c = PHASES[2]) => unitary_diamond_from_phases(&[a, b, c]);
        unitary_diamond_copies_from_phases(a = PHASES[0], b = PHASES[1], c = PHASES[2]) => unitary_diamond_copies_from_phases(&[a, b, c], 3);
        unitary_discrimination_from_phases(prior = 0.4137, a = PHASES[0], b = PHASES[1], c = PHASES[2]) => unitary_discrimination_from_phases(prior, &[a, b, c]);
        unitary_discrimination_copies_from_phases(prior = 0.4137, a = PHASES[0], b = PHASES[1], c = PHASES[2]) => unitary_discrimination_copies_from_phases(prior, &[a, b, c], 2);
        copies_for_perfect_discrimination(a = PHASES[0], b = PHASES[1], c = PHASES[2]) => copies_for_perfect_discrimination(&[a, b, c]);
        unitary_diamond_qubit(a = 0.613, b = 0.287, c = 0.213, e = 0.731) => unitary_diamond_qubit(&rotation(a, b), &rotation(c, e));
        unitary_discrimination_qubit(prior = 0.4137, a = 0.613, b = 0.287, c = 0.213, e = 0.731) => unitary_discrimination_qubit(prior, &rotation(a, b), &rotation(c, e));
    }
}

/// Whole numbers: 0, the largest `usize` (that is -1 as a bit pattern), 1, and values above the limits.
#[test]
fn whole_numbers() {
    let j = jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]);
    let m = h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]);
    for d in [
        0,
        1,
        3,
        4,
        5,
        16,
        17,
        usize::MAX,
        usize::MAX / 2 + 1,
        1 << 32,
    ] {
        run("choi_of_unitary", &[], || {
            choi_of_unitary(d, &rotation(0.6, 0.2), &mut zeros(16))
        });
        run("choi_from_kraus", &[], || {
            choi_from_kraus(d, d, &good_kraus(), &mut zeros(16))
        });
        run("choi_from_kraus_mixed", &[], || {
            choi_from_kraus(d, 2, &good_kraus(), &mut zeros(16))
        });
        run("choi_output_trace", &[], || {
            choi_output_trace(d, 2, &j, &mut zeros(4))
        });
        run("choi_output_trace_out", &[], || {
            choi_output_trace(2, d, &j, &mut zeros(4))
        });
        run("hermitian_eigenvalues", &[], || {
            hermitian_eigenvalues(d, &m, &mut [0.0; 2])
        });
        run("hermitian_eigen", &[], || {
            hermitian_eigen(d, &m, &mut [0.0; 2], &mut zeros(4))
        });
        run("psd_sqrt", &[], || psd_sqrt(d, &m, &mut zeros(4)));
        run("pauli_twirl", &[], || pauli_twirl(d, &j, &mut [0.0; 4]));
        run("pauli_transfer_matrix", &[], || {
            pauli_transfer_matrix(d, &j, &mut [0.0; 16])
        });
        run("weyl_channel_choi", &[], || {
            weyl_channel_choi(d, &P, &mut zeros(16))
        });
    }
}

#[test]
fn whole_numbers_of_the_scalar_functions() {
    let j = jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]);
    let m = h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]);
    for d in [
        0,
        1,
        3,
        4,
        5,
        16,
        17,
        usize::MAX,
        usize::MAX / 2 + 1,
        1 << 32,
    ] {
        let n = |name: &str, call: &dyn Fn() -> Result<f64, Error>| run(name, &[], call);
        n("average_gate_fidelity", &|| average_gate_fidelity(d, &j));
        n("process_fidelity", &|| process_fidelity(d, &j));
        n("unitarity", &|| unitarity(d, &j));
        n("trace_norm", &|| trace_norm(d, &m));
        n("operator_norm", &|| operator_norm(d, &m));
        n("schatten_norm", &|| schatten_norm(d, &m, 2.0));
        n("state_fidelity", &|| state_fidelity(d, &m, &m));
        n("helstrom_success", &|| helstrom_success(d, 0.5, &m, &m));
        n("diamond_bounds", &|| {
            diamond_bounds(d, 2, &j).map(|b| b.lower)
        });
        n("diamond_bounds_out", &|| {
            diamond_bounds(2, d, &j).map(|b| b.upper)
        });
        n("diamond_distance_bounds", &|| {
            diamond_distance_bounds(d, d, &j, &j).map(|b| b.lower)
        });
        n("diamond_lower_at", &|| diamond_lower_at(d, 2, &j, &m));
        n("diamond_lower_product", &|| {
            diamond_lower_product(d, d, &j, &m)
        });
        n("pauli_diagonal_diamond", &|| {
            pauli_diagonal_diamond(d, &[1.0, 0.9, 0.8, 0.7])
        });
        n("pauli_channel_diamond", &|| {
            pauli_channel_diamond(d, &P, &Q)
        });
        n("pauli_channel_discrimination", &|| {
            pauli_channel_discrimination(0.5, d, &P, &Q)
        });
        n("weyl_channel_diamond", &|| weyl_channel_diamond(d, &P, &Q));
        n("dephasing_diamond", &|| dephasing_diamond(d, 0.3, 0.2));
        n("depolarizing_diamond", &|| {
            depolarizing_diamond(d, 0.3, 0.2)
        });
        n("depolarizing_discrimination", &|| {
            depolarizing_discrimination(0.5, d, 0.3, 0.2)
        });
    }
}

#[test]
fn whole_numbers_of_the_copies() {
    for copies in [0_u32, 1, 2, u32::MAX, u32::MAX - 1, 1 << 31] {
        run("unitary_diamond_copies_from_phases", &[], || {
            unitary_diamond_copies_from_phases(&PHASES, copies)
        });
        run("unitary_discrimination_copies_from_phases", &[], || {
            unitary_discrimination_copies_from_phases(0.4, &PHASES, copies)
        });
    }
}

/// Empty lists and lists of a wrong length.
#[test]
fn wrong_lengths() {
    let j = jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]);
    let m = h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]);
    let nothing: [Complex<f64>; 0] = [];
    let lists = [&nothing[..], &m[..1], &m[..3], &j[..5], &j[..15], &j[..]];
    for l in lists {
        run("choi_from_kraus", &[], || {
            choi_from_kraus(2, 2, l, &mut zeros(16))
        });
        run("choi_of_unitary", &[], || {
            choi_of_unitary(2, l, &mut zeros(16))
        });
        run("choi_output_trace", &[], || {
            choi_output_trace(2, 2, l, &mut zeros(4))
        });
        run("hermitian_eigenvalues", &[], || {
            hermitian_eigenvalues(2, l, &mut [0.0; 2])
        });
        run("hermitian_eigen", &[], || {
            hermitian_eigen(2, l, &mut [0.0; 2], &mut zeros(4))
        });
        run("psd_sqrt", &[], || psd_sqrt(2, l, &mut zeros(4)));
        run("trace_norm", &[], || trace_norm(2, l));
        run("operator_norm", &[], || operator_norm(2, l));
        run("schatten_norm", &[], || schatten_norm(2, l, 2.0));
        run("state_fidelity", &[], || state_fidelity(2, l, &m));
        run("state_fidelity_sigma", &[], || state_fidelity(2, &m, l));
        run("helstrom_success", &[], || helstrom_success(2, 0.5, l, &m));
        run("diamond_bounds", &[], || diamond_bounds(2, 2, l));
        run("diamond_distance_bounds", &[], || {
            diamond_distance_bounds(2, 2, l, &j)
        });
        run("diamond_distance_bounds_second", &[], || {
            diamond_distance_bounds(2, 2, &j, l)
        });
        run("diamond_lower_at", &[], || diamond_lower_at(2, 2, l, &m));
        run("diamond_lower_at_sigma", &[], || {
            diamond_lower_at(2, 2, &j, l)
        });
        run("diamond_lower_product", &[], || {
            diamond_lower_product(2, 2, &j, l)
        });
        run("diamond_lower_product_choi", &[], || {
            diamond_lower_product(2, 2, l, &m)
        });
        run("pauli_twirl", &[], || pauli_twirl(1, l, &mut [0.0; 4]));
        run("pauli_transfer_matrix", &[], || {
            pauli_transfer_matrix(1, l, &mut [0.0; 16])
        });
        run("process_fidelity", &[], || process_fidelity(2, l));
        run("average_gate_fidelity", &[], || average_gate_fidelity(2, l));
        run("unitarity", &[], || unitarity(1, l));
        run("unitary_diamond_qubit", &[], || {
            unitary_diamond_qubit(l, &m)
        });
        run("unitary_diamond_qubit_second", &[], || {
            unitary_diamond_qubit(&m, l)
        });
        run("unitary_discrimination_qubit", &[], || {
            unitary_discrimination_qubit(0.5, l, &m)
        });
        run("unitary_discrimination_qubit_second", &[], || {
            unitary_discrimination_qubit(0.5, &m, l)
        });
    }
}

#[test]
fn wrong_lengths_of_the_outputs() {
    let j = jm(jgood()[0], jgood()[1], jgood()[2], jgood()[3]);
    let m = h(HGOOD[0], HGOOD[1], HGOOD[2], HGOOD[3]);
    let short_out = [0_usize, 1, 3, 15];
    for k in short_out {
        run("choi_from_kraus_out", &[], || {
            choi_from_kraus(2, 2, &good_kraus(), &mut zeros(k))
        });
        run("choi_of_unitary_out", &[], || {
            choi_of_unitary(2, &rotation(0.6, 0.2), &mut zeros(k))
        });
        run("choi_output_trace_out", &[], || {
            choi_output_trace(2, 2, &j, &mut zeros(k))
        });
        run("hermitian_eigenvalues_out", &[], || {
            hermitian_eigenvalues(2, &m, &mut vec![0.0; k.min(1)])
        });
        run("hermitian_eigen_out", &[], || {
            hermitian_eigen(2, &m, &mut [0.0; 2], &mut zeros(k))
        });
        run("psd_sqrt_out", &[], || psd_sqrt(2, &m, &mut zeros(k)));
        run("pauli_twirl_out", &[], || {
            pauli_twirl(1, &j, &mut vec![0.0; k])
        });
        run("pauli_transfer_matrix_out", &[], || {
            pauli_transfer_matrix(1, &j, &mut vec![0.0; k])
        });
        run("weyl_channel_choi_out", &[], || {
            weyl_channel_choi(2, &P, &mut zeros(k))
        });
    }
}

#[test]
fn wrong_lengths_of_the_real_lists() {
    let reals: [&[f64]; 6] = [
        &[],
        &[0.5],
        &[0.5, 0.5],
        &[0.2, 0.3, 0.4],
        &[0.1; 5],
        &[0.1; 17],
    ];
    for r in reals {
        run("pauli_channel_diamond", &[], || {
            pauli_channel_diamond(1, r, &Q)
        });
        run("pauli_channel_diamond_q", &[], || {
            pauli_channel_diamond(1, &P, r)
        });
        run("pauli_channel_discrimination", &[], || {
            pauli_channel_discrimination(0.5, 1, r, &Q)
        });
        run("pauli_channel_discrimination_q", &[], || {
            pauli_channel_discrimination(0.5, 1, &P, r)
        });
        run("pauli_diagonal_diamond", &[], || {
            pauli_diagonal_diamond(1, r)
        });
        run("qubit_ptm_diamond", &[], || qubit_ptm_diamond(r, &RGOOD));
        run("qubit_ptm_diamond_b", &[], || qubit_ptm_diamond(&RGOOD, r));
        run("qubit_ptm_discrimination", &[], || {
            qubit_ptm_discrimination(0.5, r, &RGOOD)
        });
        run("qubit_ptm_discrimination_b", &[], || {
            qubit_ptm_discrimination(0.5, &RGOOD, r)
        });
        run("weyl_channel_diamond", &[], || {
            weyl_channel_diamond(2, r, &Q)
        });
        run("weyl_channel_diamond_q", &[], || {
            weyl_channel_diamond(2, &P, r)
        });
        run("weyl_channel_choi", &[], || {
            weyl_channel_choi(2, r, &mut zeros(16))
        });
        run("unitary_diamond_from_phases", &[], || {
            unitary_diamond_from_phases(r)
        });
        run("unitary_diamond_copies_from_phases", &[], || {
            unitary_diamond_copies_from_phases(r, 2)
        });
        run("unitary_discrimination_from_phases", &[], || {
            unitary_discrimination_from_phases(0.5, r)
        });
        run("unitary_discrimination_copies_from_phases", &[], || {
            unitary_discrimination_copies_from_phases(0.5, r, 2)
        });
        run("copies_for_perfect_discrimination", &[], || {
            copies_for_perfect_discrimination(r)
        });
    }
}

// not here: batch_kernel: a SIMD kernel helper with no public numeric inputs; compared with the scalar kernel in tests/batch_simd.rs
// not here: force_scalar_kernel: a switch with no numbers to test; used in tests/batch_simd.rs
