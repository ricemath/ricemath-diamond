//! Witness fixture replay (routes O and X) and independent route P properties.
#[cfg(test)]
mod common;

use ricemath_diamond::witness::{diamond_lower_at, diamond_lower_product};
use ricemath_diamond::{Complex, Error, Float, hermitian_eigenvalues};

fn evaluate<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<T, Error> {
    let n = i[0] * i[1];
    let (j, input) = common::split(a, 2 * n * n);
    if name == "diamond_lower_at" {
        diamond_lower_at(i[0], i[1], &common::cm(j), &common::cm(input))
    } else {
        diamond_lower_product(i[0], i[1], &common::cm(j), &common::cm(input))
    }
}

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("diamond_lower_at", |_, i, a| {
        evaluate("diamond_lower_at", i, a).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (27, 5));
    let r = common::replay::<T, _>("diamond_lower_product", |_, i, a| {
        evaluate("diamond_lower_product", i, a).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (14, 3));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}
#[test]
fn replay_f32() {
    replay_all::<f32>();
}

// Given every value row, when evaluated, then the result is bounded by ||J||_1;
// the maximally mixed sigma gives ||J||_1 / d_in.
fn choi_properties<T: Float>() {
    let t = common::Table::read::<T>();
    let (f, e, a, i) = (
        t.col("function"),
        t.col("error"),
        t.col("args"),
        t.col("ints"),
    );
    let mut count = 0;
    for r in t.rows.iter().filter(|r| {
        matches!(r[f].as_str(), "diamond_lower_at" | "diamond_lower_product") && r[e] == "-"
    }) {
        let dims = common::ints(&r[i]);
        let args = common::args::<T>(&r[a]);
        let n = dims[0] * dims[1];
        let j = common::cm(&args[..2 * n * n]);
        let mut eigen = vec![T::ZERO; n];
        hermitian_eigenvalues(n, &j, &mut eigen).unwrap();
        let norm = eigen.iter().fold(T::ZERO, |s, v| s + v.abs());
        let y = evaluate(&r[f], &dims, &args).unwrap();
        assert!(common::within(
            (y - norm).to_f64(),
            64.0 * common::eps::<T>() * norm.to_f64().max(1.0)
        ));
        let mut sigma = common::zeros(dims[0] * dims[0]);
        for k in 0..dims[0] {
            sigma[k * dims[0] + k] = Complex::real(T::ONE / T::from_usize(dims[0]));
        }
        let mixed = diamond_lower_at(dims[0], dims[1], &j, &sigma).unwrap();
        assert!(common::close(mixed, norm / T::from_usize(dims[0]), 64.0));
        count += 1;
    }
    assert_eq!(count, 33);
}

#[test]
fn choi_bounds_both_precisions() {
    choi_properties::<f64>();
    choi_properties::<f32>();
}

// Given three pure reference states, when contracted, then conjugate product inputs agree.
fn pure_states<T: Float>() {
    let mut j = common::zeros(16);
    for i in 0..4 {
        for k in 0..=i {
            let z = Complex::new(
                T::from_usize(i + k + 1),
                if i == k { T::ZERO } else { T::from_f64(0.25) },
            );
            j[i * 4 + k] = z;
            j[k * 4 + i] = z.conj();
        }
    }
    let h = T::HALF;
    for psi in [
        [Complex::one(), Complex::zero()],
        [Complex::new(h, h), Complex::new(h, -h)],
        [
            Complex::new(T::from_f64(0.6), T::ZERO),
            Complex::new(T::ZERO, T::from_f64(0.8)),
        ],
    ] {
        let sigma: Vec<_> = psi
            .iter()
            .flat_map(|x| psi.iter().map(move |y| *x * y.conj()))
            .collect();
        let ket: Vec<_> = psi.iter().map(|z| z.conj()).collect();
        let a = diamond_lower_at(2, 2, &j, &sigma).unwrap();
        let b = diamond_lower_product(2, 2, &j, &ket).unwrap();
        assert!(common::close(a, b, 64.0));
    }
    for diag in [[T::ONE, T::ONE], [T::from_f64(1.25), T::from_f64(-0.25)]] {
        let sigma = [
            Complex::real(diag[0]),
            Complex::zero(),
            Complex::zero(),
            Complex::real(diag[1]),
        ];
        assert!(matches!(
            diamond_lower_at(2, 2, &j, &sigma),
            Err(Error::InvalidInput { name: "sigma", .. })
        ));
    }
}

#[test]
fn pure_states_and_invalid_sigma() {
    pure_states::<f64>();
    pure_states::<f32>();
}

// Given every f32 value row, when also evaluated in f64, then the two precisions agree.
#[test]
fn f32_agrees_with_f64() {
    let t = common::Table::read::<f32>();
    let (f, e, a, i, s) = (
        t.col("function"),
        t.col("error"),
        t.col("args"),
        t.col("ints"),
        t.col("scale"),
    );
    let mut count = 0;
    for r in t.rows.iter().filter(|r| {
        matches!(r[f].as_str(), "diamond_lower_at" | "diamond_lower_product") && r[e] == "-"
    }) {
        let dims = common::ints(&r[i]);
        let y32 = evaluate(&r[f], &dims, &common::args::<f32>(&r[a]))
            .unwrap()
            .to_f64();
        let y64 = evaluate(&r[f], &dims, &common::args::<f64>(&r[a])).unwrap();
        assert!(common::within(
            (y32 - y64).abs(),
            128.0 * common::eps::<f32>() * common::num(&r[s])
        ));
        count += 1;
    }
    assert_eq!(count, 33);
}
