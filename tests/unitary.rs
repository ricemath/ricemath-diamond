//! Tests of the diamond-norm distance of two unitary channels (seed): the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_diamond::unitary::{unitary_diamond_from_phases, unitary_diamond_qubit};
use ricemath_diamond::{Complex, Error, Float};

fn qubit<T: Float>(a: &[T]) -> Result<Vec<T>, Error> {
    let (u, v) = common::split(a, 8);
    unitary_diamond_qubit(&common::cm(u), &common::cm(v)).map(|d| vec![d])
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("unitary_diamond_from_phases", |_, _, a| {
        unitary_diamond_from_phases(a).map(|d| vec![d])
    });
    let b = common::replay::<T, _>("unitary_diamond_qubit", |_, _, a| qubit(a));
    [(a.rows, a.error_rows), (b.rows, b.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(26, 4), (14, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(26, 4), (14, 3)]);
}

/// A diagonal unitary `diag(exp(i theta_k))` as a row-major `2 x 2` matrix.
fn diag2(t0: f64, t1: f64) -> [Complex<f64>; 4] {
    [
        Complex::new(t0.cos(), t0.sin()),
        Complex::zero(),
        Complex::zero(),
        Complex::new(t1.cos(), t1.sin()),
    ]
}

/// Route P: the order of the phases and a common shift do not change the result; the result
/// is in `[0, 2]`; the qubit form of `I` and `diag(exp(i t0), exp(i t1))` equals the phase form;
/// a global phase of `v` does not change the qubit form.
#[test]
fn order_shift_range_and_the_two_forms() {
    let phases = [0.25_f64, 2.5, 1.0, 0.75];
    let d = unitary_diamond_from_phases(&phases).unwrap();
    let mut rev = phases;
    rev.reverse();
    assert!(common::close(
        unitary_diamond_from_phases(&rev).unwrap(),
        d,
        4.0
    ));
    let shifted: Vec<f64> = phases.iter().map(|p| p + 3.0).collect();
    assert!(common::close(
        unitary_diamond_from_phases(&shifted).unwrap(),
        d,
        64.0
    ));
    assert!((0.0..=2.0).contains(&d));
    let id = diag2(0.0, 0.0);
    for (t0, t1) in [(0.0, 0.5), (0.25, 2.0), (-1.0, 1.5), (0.0, 3.0)] {
        let q = unitary_diamond_qubit(&id, &diag2(t0, t1)).unwrap();
        let p = unitary_diamond_from_phases(&[t0, t1]).unwrap();
        assert!(common::close(q, p, 16.0), "{t0} {t1}: {q} {p}");
        let rotated = diag2(t0 + 0.7, t1 + 0.7);
        let g = unitary_diamond_qubit(&id, &rotated).unwrap();
        assert!(common::close(g, q, 16.0));
    }
}

/// Route P: f32 agrees with f64 within 64 eps of f32 for every value row of the phases.
#[test]
fn f32_agrees_with_f64() {
    let t = common::Table::read::<f32>();
    let (f, e, a) = (t.col("function"), t.col("error"), t.col("args"));
    let mut n = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| r[f] == "unitary_diamond_from_phases" && r[e] == "-")
    {
        let x32 = common::args::<f32>(&r[a]);
        let x64 = common::args::<f64>(&r[a]);
        let big = x64.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
        let y32 = unitary_diamond_from_phases(&x32).unwrap().to_f64();
        let y64 = unitary_diamond_from_phases(&x64).unwrap();
        assert!(common::within(
            (y32 - y64).abs(),
            64.0 * common::eps::<f32>() * big
        ));
        n += 1;
    }
    assert_eq!(n, 22);
}

/// The input checks come first, in the order of the arguments.
#[test]
fn errors_name_the_first_bad_argument() {
    let bad = [Complex::new(f64::NAN, 0.0); 4];
    assert!(matches!(
        unitary_diamond_qubit(&bad, &bad[..2]),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    assert!(matches!(
        unitary_diamond_from_phases(&[f32::NAN]),
        Err(Error::InvalidInput { name: "phases", .. })
    ));
}
