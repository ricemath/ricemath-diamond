//! Parallel-copy distances: oracle replay, independent tensor spectra, and properties.
#[cfg(test)]
mod common;
use ricemath_diamond::discrim::{
    copies_for_perfect_discrimination as count, unitary_diamond_copies_from_phases as diamond,
    unitary_discrimination_copies_from_phases as success,
};
use ricemath_diamond::{Error, Float, unitary_diamond_from_phases};

fn replay<T: Float>(file: &str) {
    let t = common::Table::read_file(file);
    let mut counts = [0; 3];
    for r in &t.rows {
        let a = common::args::<T>(&r[t.col("args")]);
        let n = common::ints(&r[t.col("ints")]);
        let f = &r[t.col("function")];
        let y = if f == "copies_for_perfect_discrimination" {
            count(&a).map(f64::from)
        } else if f == "unitary_diamond_copies_from_phases" {
            diamond(&a, u32::try_from(n[0]).unwrap()).map(Float::to_f64)
        } else {
            success(a[0], &a[1..], u32::try_from(n[0]).unwrap()).map(Float::to_f64)
        };
        let e = &r[t.col("error")];
        if e != "-" {
            match y.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(e, &format!("InvalidInput:{name}")),
                other => assert!(matches!(other, Error::NoValue { .. }) && e == "NoValue"),
            }
            counts[2] += 1;
            continue;
        }
        let o = common::nums(&r[t.col("o")])[0];
        let bound =
            common::num(&r[t.col("k")]) * common::eps::<T>() * common::num(&r[t.col("scale")]);
        let y = y.unwrap();
        if f == "copies_for_perfect_discrimination" {
            assert_eq!(y.to_bits(), o.to_bits());
        } else {
            assert!(common::within((y - o).abs(), bound), "{r:?}: {y}");
        }
        counts[0] += 1;
        for x in common::nums(&r[t.col("x")]) {
            assert!(common::within(
                (x - o).abs(),
                1e-6 * common::num(&r[t.col("scale")])
            ));
            counts[1] += 1;
        }
    }
    assert_eq!(counts, [29, 20, 9]);
}
#[test]
fn oracle_rows() {
    replay::<f64>("../data/copies.tsv");
    replay::<f32>("../data/copies_f32.tsv");
}
fn properties<T: Float>() {
    for p in [
        &[0.0, 0.125][..],
        &[-0.25, 0.25],
        &[0.0, 2.1, 4.2],
        &[1000.0, 1000.25],
    ] {
        let p: Vec<T> = p.iter().copied().map(T::from_f64).collect();
        assert!(common::close(
            diamond(&p, 1).unwrap(),
            unitary_diamond_from_phases(&p).unwrap(),
            8.0
        ));
        let mut prev = T::ZERO;
        for n in [1, 2, 3, 7, 1000] {
            let d = diamond(&p, n).unwrap();
            assert!(d >= prev);
            assert!(common::close(
                success(T::HALF, &p, n).unwrap(),
                (T::ONE + d * T::HALF) * T::HALF,
                8.0
            ));
            prev = d;
        }
        let n = count(&p).unwrap();
        assert!(common::close(diamond(&p, n).unwrap(), T::TWO, 0.0));
        if n > 1 {
            assert!(diamond(&p, n - 1).unwrap() < T::TWO);
        }
    }
    for a in [
        T::from_f64(2.0_f64.powi(-28)),
        T::from_f64(2.0_f64.powi(-30)),
    ] {
        let p = [T::ZERO, a];
        let n = count(&p).unwrap();
        assert!(T::from_u32(n) * a >= T::from_f64(core::f64::consts::PI));
        assert!(T::from_u32(n - 1) * a < T::from_f64(core::f64::consts::PI));
    }
}
#[test]
fn copy_properties_and_integer_rounding() {
    properties::<f64>();
    properties::<f32>();
}
