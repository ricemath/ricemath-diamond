//! Unitary discrimination: fixture routes O and X, and independent route P properties.

#[cfg(test)]
mod common;

use ricemath_diamond::discrim::{
    unitary_discrimination_from_phases, unitary_discrimination_qubit,
};
use ricemath_diamond::unitary::unitary_diamond_from_phases;
use ricemath_diamond::{Complex, Error, Float};

fn phases<T: Float>(a: &[T]) -> Result<T, Error> {
    let (w, p) = common::split(a, 1);
    unitary_discrimination_from_phases(w[0], p)
}

fn qubit<T: Float>(a: &[T]) -> Result<T, Error> {
    let (w, rest) = common::split(a, 1);
    let (u, v) = common::split(rest, 8);
    unitary_discrimination_qubit(w[0], &common::cm(u), &common::cm(v))
}

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("unitary_discrimination_from_phases", |_, _, a| {
        phases(a).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (13, 3));
    let r = common::replay::<T, _>("unitary_discrimination_qubit", |_, _, a| {
        qubit(a).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (7, 2));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn diag2<T: Float>(t0: T, t1: T) -> [Complex<T>; 4] {
    [
        Complex::new(t0.cos(), t0.sin()),
        Complex::zero(),
        Complex::zero(),
        Complex::new(t1.cos(), t1.sin()),
    ]
}

fn prior_properties<T: Float>() {
    let id = diag2(T::ZERO, T::ZERO);
    for p in [vec![0.0, 0.25], vec![-1.0, 1.5], vec![0.0, 2.1, 4.2]] {
        let p: Vec<T> = p.into_iter().map(T::from_f64).collect();
        let equal = unitary_discrimination_from_phases(T::HALF, &p).unwrap();
        let expected = (T::ONE + unitary_diamond_from_phases(&p).unwrap() * T::HALF) * T::HALF;
        assert!(common::close(equal, expected, 8.0));
        for w in [T::ZERO, T::ONE] {
            let y = unitary_discrimination_from_phases(w, &p).unwrap();
            assert_eq!(y.to_f64().to_bits(), 1.0_f64.to_bits());
            let v = diag2(p[0], p[1]);
            let y = unitary_discrimination_qubit(w, &id, &v).unwrap();
            assert_eq!(y.to_f64().to_bits(), 1.0_f64.to_bits());
        }
    }
    for (t0, t1) in [(0.0, 0.5), (0.25, 2.0), (-1.0, 1.5), (0.0, 3.0)] {
        let p = [T::from_f64(t0), T::from_f64(t1)];
        let v = diag2(p[0], p[1]);
        for w in [0.0, 0.125, 0.5, 0.75, 1.0] {
            let w = T::from_f64(w);
            let q = unitary_discrimination_qubit(w, &id, &v).unwrap();
            let p = unitary_discrimination_from_phases(w, &p).unwrap();
            assert!(common::close(q, p, 16.0));
        }
    }
}

#[test]
fn equal_prior_endpoints_and_two_forms() {
    prior_properties::<f64>();
    prior_properties::<f32>();
}

fn value_properties<T: Float>() {
    let t = common::Table::read::<T>();
    let (f, e, a) = (t.col("function"), t.col("error"), t.col("args"));
    let mut n = 0;
    for r in t.rows.iter().filter(|r| {
        (r[f] == "unitary_discrimination_from_phases" || r[f] == "unitary_discrimination_qubit")
            && r[e] == "-"
    }) {
        let x = common::args::<T>(&r[a]);
        let y = if r[f] == "unitary_discrimination_from_phases" {
            phases(&x)
        } else {
            qubit(&x)
        }
        .unwrap();
        let lower = x[0].max(T::ONE - x[0]);
        let bound = T::from_f64(4.0) * T::EPSILON;
        assert!(y >= lower - bound && y <= T::ONE + bound);
        n += 1;
    }
    assert_eq!(n, 15);
}

#[test]
fn every_value_is_a_probability_above_the_prior() {
    value_properties::<f64>();
    value_properties::<f32>();
}

#[test]
fn f32_agrees_with_f64_for_both_forms() {
    let t = common::Table::read::<f32>();
    let (f, e, a) = (t.col("function"), t.col("error"), t.col("args"));
    let mut n = 0;
    for r in t.rows.iter().filter(|r| {
        (r[f] == "unitary_discrimination_from_phases" || r[f] == "unitary_discrimination_qubit")
            && r[e] == "-"
    }) {
        let x32 = common::args::<f32>(&r[a]);
        let x64 = common::args::<f64>(&r[a]);
        let (y32, y64) = if r[f] == "unitary_discrimination_from_phases" {
            (phases(&x32).unwrap(), phases(&x64).unwrap())
        } else {
            (qubit(&x32).unwrap(), qubit(&x64).unwrap())
        };
        assert!(common::within(
            (y32.to_f64() - y64).abs(),
            64.0 * common::eps::<f32>()
        ));
        n += 1;
    }
    assert_eq!(n, 15);
}

fn input_order<T: Float>() {
    let id = diag2(T::ZERO, T::ZERO);
    let bad = [Complex::new(T::NAN, T::ZERO); 4];
    for w in [T::from_f64(1.5), -T::ONE, T::NAN, T::INFINITY] {
        assert!(matches!(
            unitary_discrimination_from_phases(w, &[]),
            Err(Error::InvalidInput { name: "prior", .. })
        ));
        assert!(matches!(
            unitary_discrimination_qubit(w, &bad, &[]),
            Err(Error::InvalidInput { name: "prior", .. })
        ));
    }
    assert!(matches!(
        unitary_discrimination_qubit(T::HALF, &bad, &[]),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    assert!(matches!(
        unitary_discrimination_qubit(T::HALF, &id, &bad),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    // Even an endpoint prior must validate the remaining arguments.
    assert!(matches!(
        unitary_discrimination_from_phases(T::ZERO, &[T::NAN]),
        Err(Error::InvalidInput { name: "phases", .. })
    ));
    assert!(matches!(
        unitary_discrimination_qubit(T::ONE, &id, &bad),
        Err(Error::InvalidInput { name: "v", .. })
    ));
}

#[test]
fn errors_name_the_first_bad_argument() {
    input_order::<f64>();
    input_order::<f32>();
}
