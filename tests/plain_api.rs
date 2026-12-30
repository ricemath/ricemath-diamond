//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! Not here (C only, no Rust function): `error_kind`, `error_kind_name`, `version`.

use core::fmt::Debug;
use ricemath_diamond::{discrim::*, norms::*, pauli::*, twirl::*, *};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn cx(pairs: &[f64]) -> Vec<Complex<f64>> {
    pairs.chunks(2).map(|p| Complex::new(p[0], p[1])).collect()
}

fn rotation(angle: f64, phase: f64) -> Vec<Complex<f64>> {
    let (c, s) = (libm::cos(angle), libm::sin(angle));
    let (pr, pi) = (libm::cos(phase), libm::sin(phase));
    cx(&[c * pr, c * pi, -s, 0.0, s, 0.0, c * pr, -c * pi])
}

fn kraus() -> Vec<Complex<f64>> {
    cx(&[
        0.9137, 0.0213, 0.0411, -0.0302, 0.0197, 0.0653, 0.8419, -0.0127, // K0
        0.2913, 0.1021, 0.3307, 0.0114, -0.1209, 0.2218, 0.3845, 0.0731, // K1
    ])
}

fn choi() -> Vec<Complex<f64>> {
    let mut out = vec![Complex::zero(); 16];
    choi_from_kraus(2, 2, &kraus(), &mut out).unwrap();
    out
}

fn choi2() -> Vec<Complex<f64>> {
    let mut out = vec![Complex::zero(); 16];
    choi_of_unitary(2, &rotation(0.613, 0.287), &mut out).unwrap();
    out
}

fn herm() -> Vec<Complex<f64>> {
    cx(&[1.3171, 0.0, 0.3517, 0.2113, 0.3517, -0.2113, 0.9023, 0.0])
}

fn rho() -> Vec<Complex<f64>> {
    cx(&[0.6731, 0.0, 0.1319, 0.0877, 0.1319, -0.0877, 0.3269, 0.0])
}

fn sigma() -> Vec<Complex<f64>> {
    cx(&[0.4417, 0.0, -0.0713, 0.1931, -0.0713, -0.1931, 0.5583, 0.0])
}

fn ket() -> Vec<Complex<f64>> {
    let (a, b) = (cx(&[0.6171, 0.1]), cx(&[0.7213, -0.3]));
    let norm = libm::sqrt(a[0].norm_sqr() + b[0].norm_sqr());
    vec![a[0].scale(1.0 / norm), b[0].scale(1.0 / norm)]
}

const PQ: [f64; 4] = [0.8123, 0.0713, 0.0561, 0.0603];
const PR: [f64; 4] = [0.7211, 0.1109, 0.0937, 0.0743];
const PHASES: [f64; 3] = [0.3171, 1.1207, 2.2713];

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        average_gate_fidelity(2, &choi());
        with(&vec![Complex::zero(); 16], |out| choi_from_kraus(2, 2, &kraus(), out));
        with(&vec![Complex::zero(); 16], |out| choi_of_unitary(2, &rotation(0.613, 0.287), out));
        with(&[Complex::zero(); 4], |out| choi_output_trace(2, 2, &choi(), out));
        copies_for_perfect_discrimination(&PHASES);
        copies_for_perfect_discrimination(&[0.1017, 0.2039]);
        dephasing_diamond(2, 0.3173, 0.1127);
        dephasing_diamond(3, 0.2173, 0.4127);
        depolarizing_diamond(2, 0.3173, 0.1127);
        depolarizing_diamond(4, 0.0713, 0.4417);
        depolarizing_discrimination(0.4137, 2, 0.3173, 0.1127);
        depolarizing_discrimination(0.6137, 3, 0.1173, 0.2127);
        diamond_bounds(2, 2, &choi());
        diamond_bounds(2, 2, &choi2());
        diamond_distance_bounds(2, 2, &choi(), &choi2());
        diamond_lower_at(2, 2, &choi(), &sigma());
        diamond_lower_at(2, 2, &choi2(), &rho());
        diamond_lower_product(2, 2, &choi(), &ket());
        helstrom_success(2, 0.4137, &rho(), &sigma());
        with(&[0.0; 2], |out| hermitian_eigenvalues(2, &herm(), out));
        with(&[0.0; 2], |out| hermitian_eigenvalues(2, &rho(), out));
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[Complex::zero(); 4], |out| psd_sqrt(2, &rho(), out));
        operator_norm(2, &herm());
        operator_norm(2, &sigma());
        trace_norm(2, &herm());
        trace_norm(4, &choi());
        schatten_norm(2, &herm(), 3.3173);
        schatten_norm(2, &rho(), 1.5173);
        pauli_channel_diamond(1, &PQ, &PR);
        pauli_channel_discrimination(0.4137, 1, &PQ, &PR);
        pauli_diagonal_diamond(1, &[1.0, 0.9113, 0.7219, 0.8123]);
        with(&[0.0; 16], |out| pauli_transfer_matrix(1, &choi(), out));
        with(&[0.0; 4], |out| pauli_twirl(1, &choi(), out));
        process_fidelity(2, &choi());
        unitarity(1, &choi());
        qubit_ptm_diamond(&[0.9113, 0.7219, 0.8123], &[0.8713, 0.7919, 0.7523]);
        qubit_ptm_discrimination(0.4137, &[0.9113, 0.7219, 0.8123], &[0.8713, 0.7919, 0.7523]);
        state_fidelity(2, &rho(), &sigma());
        unitary_diamond_copies_from_phases(&PHASES, 3);
        unitary_diamond_from_phases(&PHASES);
        unitary_diamond_qubit(&rotation(0.613, 0.287), &rotation(0.213, 0.731));
        unitary_discrimination_copies_from_phases(0.4137, &PHASES, 2);
        unitary_discrimination_from_phases(0.4137, &PHASES);
        unitary_discrimination_qubit(0.4137, &rotation(0.613, 0.287), &rotation(0.213, 0.731));
        with(&vec![Complex::zero(); 16], |out| weyl_channel_choi(2, &PQ, out));
        weyl_channel_diamond(2, &PQ, &PR);
        with(&[0.0; 2], |out| hermitian_eigenvalues(2, &sigma(), out));
        with(&[Complex::zero(); 4], |out| psd_sqrt(2, &sigma(), out));
    }
    .to_vec()
}

fn eigen_calls() -> Vec<(&'static str, String)> {
    let mut values = [0.0; 2];
    let mut vectors = vec![Complex::zero(); 4];
    let result = hermitian_eigen(2, &herm(), &mut values, &mut vectors);
    vec![(
        "hermitian_eigen(2, &herm(), &mut values, &mut vectors)",
        text(&(result, values, vectors)),
    )]
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls(), eigen_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: batch_kernel: a SIMD kernel helper with no public numeric inputs; compared with the scalar kernel in tests/batch_simd.rs
// not here: force_scalar_kernel: a switch with no numbers to test; used in tests/batch_simd.rs
