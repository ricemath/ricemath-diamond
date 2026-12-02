//! Weyl channel oracle replay and exact-distance properties.
#[cfg(test)]
mod common;
use common::{close, within};
use ricemath_diamond::pauli::{dephasing_diamond, weyl_channel_choi, weyl_channel_diamond};
use ricemath_diamond::pauli::{depolarizing_diamond, pauli_channel_diamond};
use ricemath_diamond::{Error, Float, choi_output_trace, diamond_distance_bounds};
fn evaluate<T: Float>(f: &str, d: usize, a: &[T], short: bool) -> Result<Vec<T>, Error> {
    match f {
        "weyl_channel_diamond" => {
            let (p, q) = common::split(a, d * d);
            weyl_channel_diamond(d, p, q).map(|v| vec![v])
        }
        "dephasing_diamond" => dephasing_diamond(d, a[0], a[1]).map(|v| vec![v]),
        _ => {
            let mut j = common::zeros(if short { 0 } else { d.pow(4) });
            weyl_channel_choi(d, a, &mut j)?;
            Ok(common::flat(&j))
        }
    }
}
fn replay<T: Float>(file: &str) {
    let t = common::Table::read_file(file);
    let mut counts = [0; 3];
    for r in &t.rows {
        let a = common::args::<T>(&r[t.col("args")]);
        let d = common::ints(&r[t.col("ints")])[0];
        let got = evaluate(&r[t.col("function")], d, &a, r[t.col("variant")] == "short");
        if let Some(want) = r[t.col("error")].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{r:?}"
            );
            counts[2] += 1;
            continue;
        }
        let y = got.unwrap();
        let o = common::nums(&r[t.col("o")]);
        let x = common::nums(&r[t.col("x")]);
        assert_eq!(y.len(), o.len());
        assert_eq!(x.len(), o.len());
        let scale = common::num(&r[t.col("scale")]);
        let bound = common::num(&r[t.col("k")]) * common::eps::<T>() * scale;
        for ((v, o), x) in y.iter().zip(o).zip(x) {
            assert!(within((v.to_f64() - o).abs(), bound), "{r:?}: {v:?}");
            assert!(within((x - o).abs(), 1e-6 * scale));
        }
        counts[0] += 1;
        counts[1] += 1;
    }
    assert_eq!(counts, [24, 24, 12]);
}
#[test]
fn oracle_rows() {
    replay::<f64>("../data/weyl.tsv");
    replay::<f32>("../data/weyl_f32.tsv");
}
fn properties<T: Float>() {
    for d in [1, 2, 3, 4, 16] {
        for depolarize in [false, true] {
            let m = if depolarize { d * d } else { d };
            let weights = |v: T| {
                let mut p = vec![T::ZERO; d * d];
                p[..m].fill(v / T::from_usize(m));
                p[0] = T::ONE - v + p[0];
                p
            };
            let (p, q) = (weights(T::from_f64(0.125)), weights(T::from_f64(0.875)));
            let exact = weyl_channel_diamond(d, &p, &q).unwrap();
            let scalar = if depolarize {
                depolarizing_diamond(d, T::from_f64(0.125), T::from_f64(0.875))
            } else {
                dephasing_diamond(d, T::from_f64(0.125), T::from_f64(0.875))
            }
            .unwrap();
            assert!(close(exact, scalar, 128.0));
            if d == 2 {
                let reorder = |a: &[T]| [a[0], a[2], a[3], a[1]];
                let pauli = pauli_channel_diamond(1, &reorder(&p), &reorder(&q)).unwrap();
                assert!(close(exact, pauli, 8.0));
            }
            if d > 4 {
                continue;
            }
            let mut j = common::zeros(d.pow(4) + 1);
            let mut k = common::zeros(d.pow(4));
            j[d.pow(4)].re = T::from_f64(7.0);
            weyl_channel_choi(d, &p, &mut j).unwrap();
            assert!(close(j[d.pow(4)].re, T::from_f64(7.0), 0.0));
            j.truncate(d.pow(4));
            weyl_channel_choi(d, &q, &mut k).unwrap();
            let b = diamond_distance_bounds(d, d, &j, &k).unwrap();
            assert!(close(b.lower, exact, 256.0) && close(b.upper, exact, 256.0));
            let mut trace = common::zeros(d * d);
            choi_output_trace(d, d, &j, &mut trace).unwrap();
            for (i, z) in trace.iter().enumerate() {
                let expected = if i / d == i % d { T::ONE } else { T::ZERO };
                assert!(close(z.re, expected, 32.0));
                assert!(close(z.im, T::ZERO, 32.0));
            }
        }
    }
}
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
