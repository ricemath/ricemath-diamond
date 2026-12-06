//! Pauli-channel discrimination: oracle replay, independent Choi trace norms, and properties.
#[cfg(test)]
mod common;
use ricemath_diamond::discrim::{
    depolarizing_discrimination as depol, pauli_channel_discrimination as pauli,
    qubit_ptm_discrimination as ptm,
};
use ricemath_diamond::{Error, Float, pauli_channel_diamond};

fn run<T: Float>(f: &str, n: &[usize], a: &[T]) -> Result<T, Error> {
    let (w, rest) = (a[0], &a[1..]);
    match f {
        "pauli_channel_discrimination" => {
            let (p, q) = rest.split_at(rest.len() / 2);
            pauli(w, n[0], p, q)
        }
        "depolarizing_discrimination" => depol(w, n[0], rest[0], rest[1]),
        _ => ptm(
            w,
            rest.get(..3).unwrap_or(rest),
            rest.get(3..).unwrap_or(&[]),
        ),
    }
}

fn forms<T: Float>(w: T) {
    let ptm_probs = |l: &[T; 3]| {
        let q = T::from_f64(0.25);
        let (x, y, z) = (l[0], l[1], l[2]);
        [
            (T::ONE + x + y + z) * q,
            (T::ONE + x - y - z) * q,
            (T::ONE - x + y - z) * q,
            (T::ONE - x - y + z) * q,
        ]
    };
    let tp = |x: T| {
        let e = x * T::from_f64(0.25);
        [T::ONE - e * T::from_f64(3.0), e, e, e]
    };
    let (x, z) = (T::from_f64(0.5), T::from_f64(0.25));
    let by_pauli = pauli(w, 1, &tp(x), &tp(z)).unwrap();
    assert!(common::close(depol(w, 2, x, z).unwrap(), by_pauli, 16.0));
    let lam = |x: T| [T::ONE - x; 3];
    let by_ptm = ptm(w, &lam(x), &lam(z)).unwrap();
    assert!(common::close(by_ptm, by_pauli, 16.0));
    let (a, b) = (
        [T::HALF, T::from_f64(0.25), T::ZERO],
        [T::ZERO, T::HALF, T::HALF],
    );
    let by_pauli = pauli(w, 1, &ptm_probs(&a), &ptm_probs(&b)).unwrap();
    assert!(common::close(ptm(w, &a, &b).unwrap(), by_pauli, 16.0));
}

fn replay<T: Float>(file: &str) -> [usize; 2] {
    let t = common::Table::read_file(file);
    let mut counts = [0, 0];
    for r in &t.rows {
        let f = &r[t.col("function")];
        let n = common::ints(&r[t.col("ints")]);
        let a = common::args::<T>(&r[t.col("args")]);
        let y = run(f, &n, &a);
        let e = &r[t.col("error")];
        if e != "-" {
            match y.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(e, &format!("InvalidInput:{name}")),
                other => panic!("{r:?}: {other:?}"),
            }
            counts[1] += 1;
            continue;
        }
        let y = y.unwrap();
        let o = common::nums(&r[t.col("o")])[0];
        let scale = common::num(&r[t.col("scale")]);
        let bound = common::num(&r[t.col("k")]) * common::eps::<T>() * scale;
        assert!(
            common::within((y.to_f64() - o).abs(), bound),
            "{r:?}: {}",
            y.to_f64()
        );
        for x in common::nums(&r[t.col("x")]) {
            assert!(common::within((x - o).abs(), 1e-6 * scale), "{r:?} X");
        }
        {
            let w = a[0];
            let v = T::ONE - w;
            assert!(y >= w.min(v) && y <= T::ONE);
            if f == "pauli_channel_discrimination" {
                let (p, q) = a[1..].split_at((a.len() - 1) / 2);
                if (w.to_f64() - 0.5).abs() < 1e-12 {
                    let d = pauli_channel_diamond(n[0], p, q).unwrap();
                    assert!(common::close(y, (T::ONE + d * T::HALF) * T::HALF, 8.0));
                }
                if w.min(v).to_f64().abs() < 1e-12 {
                    assert!(common::close(y, T::ONE, 0.0));
                }
                let same = pauli(w, n[0], p, p).unwrap();
                let mass: f64 = p.iter().map(|x| x.to_f64()).sum();
                let want = f64::midpoint(1.0, (w.to_f64() - v.to_f64()).abs() * mass).min(1.0);
                assert!(common::close(
                    same,
                    T::from_f64(want),
                    4.0 * f64::from(u32::try_from(p.len()).unwrap())
                ));
                assert!(mass < 1.0 + 1e-5 && mass > 1.0 - 1e-5);
                let swapped = pauli(v, n[0], q, p).unwrap();
                assert!(common::close(swapped, y, 8.0));
            }
        }
        counts[0] += 1;
    }
    counts
}

#[test]
fn pdiscrim() {
    assert_eq!(replay::<f64>("../data/pdiscrim.tsv"), [9, 3]);
    assert_eq!(replay::<f32>("../data/pdiscrim_f32.tsv"), [9, 3]);

    for w in [0.0_f64, 0.25, 0.5, 1.0] {
        forms(w);
        forms(f32::from_f64(w));
    }

    let id = [1.0_f64, 0.0, 0.0, 0.0];
    assert!(matches!(
        pauli(2.0, 0, &id, &id),
        Err(Error::InvalidInput { name: "prior", .. })
    ));
    assert!(matches!(
        pauli(0.5, 5, &id, &id),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        pauli(0.5, 1, &id[..3], &id),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        pauli(0.5, 1, &id, &[2.0; 4]),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        depol(0.5, 0, 0.5, 0.5),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        ptm(0.5, &[0.0; 3], &[f64::NAN; 3]),
        Err(Error::InvalidInput { name: "b", .. })
    ));
}
