//! Parallel-copy distances: oracle replay, independent tensor spectra, and properties.
#[cfg(test)]
mod common;
use ricemath_diamond::discrim::{
    copies_for_perfect_discrimination as count, unitary_diamond_copies_from_phases as diamond,
    unitary_discrimination_copies_from_phases as success,
};
use ricemath_diamond::{Error, Float, unitary_diamond_from_phases as one};
fn replay<T: Float>(file: &str) {
    let t = common::Table::read_file(file);
    let mut counts = [0; 3];
    for r in &t.rows {
        let a = common::args::<T>(&r[t.col("args")]);
        let n = common::ints(&r[t.col("ints")]);
        let f = &r[t.col("function")];
        let y = if f == "copies_for_perfect_discrimination" {
            let n = count(&a);
            if let Ok(n) = n {
                assert!(common::close(diamond(&a, n).unwrap(), T::TWO, 0.0));
                if n > 1 && n < 1000 {
                    assert!(diamond(&a, n - 1).unwrap() < T::TWO);
                }
            }
            n.map(f64::from)
        } else if f == "unitary_diamond_copies_from_phases" {
            let n = u32::try_from(n[0]).unwrap();
            let d = diamond(&a, n);
            if let Ok(d) = d {
                assert!(d >= diamond(&a, n.saturating_sub(1).max(1)).unwrap());
                let single = diamond(&a, 1).unwrap();
                assert!(common::close(single, one(&a).unwrap(), 8.0));
                let p = success(T::HALF, &a, n).unwrap();
                assert!(common::close(p, (T::ONE + d * T::HALF) * T::HALF, 8.0));
            }
            d.map(Float::to_f64)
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
    assert_eq!(counts, [26, 19, 8]);
    for power in [28, 30] {
        let a = T::from_f64(2.0_f64.powi(-power));
        let n = count(&[T::ZERO, a]).unwrap();
        let pi = T::from_f64(core::f64::consts::PI);
        assert!(T::from_u32(n) * a >= pi && T::from_u32(n - 1) * a < pi);
    }
}
#[test]
fn oracle_rows() {
    replay::<f64>("../data/copies.tsv");
    replay::<f32>("../data/copies_f32.tsv");
}
