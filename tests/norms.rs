//! Replay routes O and X and route P properties of Hermitian norms and state discrimination.

#[cfg(test)]
mod common;

use ricemath_diamond::norms::{helstrom_success, operator_norm, trace_norm};
use ricemath_diamond::{Complex, Error, Float, MAX_DIM};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("trace_norm", |_, i, a| {
        trace_norm(i[0], &common::cm(a)).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (13, 2));
    let r = common::replay::<T, _>("operator_norm", |_, i, a| {
        operator_norm(i[0], &common::cm(a)).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (13, 2));
    let r = common::replay::<T, _>("helstrom_success", |_, i, a| {
        let d = i[0];
        let (w, rest) = common::split(a, 1);
        let (r, s) = common::split(rest, 2 * d * d);
        helstrom_success(d, w[0], &common::cm(r), &common::cm(s)).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (15, 4));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn homogeneous_and_ordered<T: Float>() {
    let t = common::Table::read::<T>();
    let (f, e, i, a) = (
        t.col("function"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let mut n = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| matches!(r[f].as_str(), "trace_norm" | "operator_norm") && r[e] == "-")
    {
        let d = common::ints(&r[i])[0];
        let m = common::cm(&common::args::<T>(&r[a]));
        let trace = trace_norm(d, &m).unwrap();
        let op = operator_norm(d, &m).unwrap();
        assert!(trace >= op);
        for k in [-40, 3, 40] {
            let scaled: Vec<_> = m
                .iter()
                .map(|z| Complex::new(z.re.scale_pow2(k), z.im.scale_pow2(k)))
                .collect();
            assert_eq!(
                trace_norm(d, &scaled).unwrap().to_f64().to_bits(),
                trace.scale_pow2(k).to_f64().to_bits()
            );
            assert_eq!(
                operator_norm(d, &scaled).unwrap().to_f64().to_bits(),
                op.scale_pow2(k).to_f64().to_bits()
            );
        }
        n += 1;
    }
    assert_eq!(n, 22);
}

#[test]
fn power_of_two_homogeneity_and_norm_order() {
    homogeneous_and_ordered::<f64>();
    homogeneous_and_ordered::<f32>();
}

fn states<T: Float>() {
    let half = Complex::real(T::HALF);
    let off = Complex::new(T::from_f64(0.125), T::from_f64(0.25));
    let rho = [half, off.conj(), off, half];
    let zero = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
    ];
    let one = [
        Complex::zero(),
        Complex::zero(),
        Complex::zero(),
        Complex::one(),
    ];
    for w in [T::ZERO, T::from_f64(0.3), T::ONE] {
        assert!(common::close(
            helstrom_success(2, w, &rho, &rho).unwrap(),
            w.max(T::ONE - w),
            16.0
        ));
        assert!(common::close(
            helstrom_success(2, w, &zero, &one).unwrap(),
            T::ONE,
            8.0
        ));
    }
    // Hermitian inputs need neither positive eigenvalues nor unit trace; clamp to one.
    let negative = [Complex::real(-T::TWO)];
    assert!(common::close(
        helstrom_success(1, T::ONE, &negative, &negative).unwrap(),
        T::ONE,
        0.0
    ));
}

#[test]
fn equal_and_orthogonal_states_and_clamp() {
    states::<f64>();
    states::<f32>();
}

fn evaluate<T: Float>(name: &str, d: usize, a: &[T]) -> T {
    match name {
        "trace_norm" => trace_norm(d, &common::cm(a)).unwrap(),
        "operator_norm" => operator_norm(d, &common::cm(a)).unwrap(),
        _ => {
            let (w, rest) = common::split(a, 1);
            let (r, s) = common::split(rest, 2 * d * d);
            helstrom_success(d, w[0], &common::cm(r), &common::cm(s)).unwrap()
        }
    }
}

#[test]
fn f32_agrees_with_f64() {
    let t = common::Table::read::<f32>();
    let (f, e, i, a, s) = (
        t.col("function"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
        t.col("scale"),
    );
    let mut n = 0;
    for r in t.rows.iter().filter(|r| {
        matches!(
            r[f].as_str(),
            "trace_norm" | "operator_norm" | "helstrom_success"
        ) && r[e] == "-"
    }) {
        let d = common::ints(&r[i])[0];
        let y32 = evaluate(&r[f], d, &common::args::<f32>(&r[a])).to_f64();
        let y64 = evaluate(&r[f], d, &common::args::<f64>(&r[a]));
        assert!(common::within(
            (y32 - y64).abs(),
            64.0 * common::eps::<f32>() * common::num(&r[s])
        ));
        n += 1;
    }
    assert_eq!(n, 33);
}

#[test]
fn errors_follow_argument_order() {
    let bad = [Complex::new(f64::NAN, 0.0)];
    let good = [Complex::one()];
    for d in [0, MAX_DIM + 1] {
        assert!(matches!(
            trace_norm(d, &bad),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            operator_norm(d, &bad),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(matches!(
            helstrom_success(d, -0.5, &bad, &bad),
            Err(Error::InvalidInput { name: "d", .. })
        ));
    }
    for w in [-0.5, 1.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            helstrom_success(1, w, &bad, &bad),
            Err(Error::InvalidInput { name: "prior", .. })
        ));
    }
    assert!(matches!(
        helstrom_success(1, 0.5, &bad, &bad),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        helstrom_success(1, 0.5, &good, &bad),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}
