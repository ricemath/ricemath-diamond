//! Fixture replay and route P checks for Pauli-diagonal diamond distances.
#[cfg(test)]
mod common;

use ricemath_diamond::pauli::{
    depolarizing_diamond, pauli_channel_diamond, pauli_diagonal_diamond, qubit_ptm_diamond,
};
use ricemath_diamond::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let r = common::replay::<T, _>("pauli_diagonal_diamond", |_, i, a| {
        pauli_diagonal_diamond(i[0], a).map(|v| vec![v])
    });
    let diagonal = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("pauli_channel_diamond", |_, i, a| {
        let m = 4_usize.pow(u32::try_from(i[0]).unwrap());
        let (p, q) = common::split(a, m);
        pauli_channel_diamond(i[0], p, q).map(|v| vec![v])
    });
    let channel = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("qubit_ptm_diamond", |_, _, a| {
        let (x, y) = common::split(a, 3);
        qubit_ptm_diamond(x, y).map(|v| vec![v])
    });
    let ptm = (r.rows, r.error_rows);
    let r = common::replay::<T, _>("depolarizing_diamond", |_, i, a| {
        depolarizing_diamond(i[0], a[0], a[1]).map(|v| vec![v])
    });
    [diagonal, channel, ptm, (r.rows, r.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(10, 4), (10, 4), (10, 2), (12, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(10, 4), (10, 4), (10, 2), (12, 4)]);
}

fn properties<T: Float>() {
    for n in [1, 2, 4] {
        let m = 4_usize.pow(u32::try_from(n).unwrap());
        let p: Vec<T> = (0..m)
            .map(|k| T::from_usize(k) / T::from_usize(m))
            .collect();
        let q: Vec<T> = p.iter().rev().copied().collect();
        let c: Vec<T> = p.iter().zip(&q).map(|(&x, &y)| x - y).collect();
        let d = pauli_channel_diamond(n, &p, &q).unwrap().to_f64();
        assert_eq!(
            d.to_bits(),
            pauli_channel_diamond(n, &q, &p).unwrap().to_f64().to_bits()
        );
        assert_eq!(
            d.to_bits(),
            pauli_diagonal_diamond(n, &c).unwrap().to_f64().to_bits()
        );
        assert_eq!(
            pauli_channel_diamond(n, &p, &p).unwrap().to_f64().to_bits(),
            0.0_f64.to_bits()
        );
    }
    for (p, q) in [(0.0, 1.0), (0.25, 0.75), (0.1, 0.3)] {
        let (p, q) = (T::from_f64(p), T::from_f64(q));
        let ptm = qubit_ptm_diamond(&[T::ONE - p; 3], &[T::ONE - q; 3]).unwrap();
        let dep = depolarizing_diamond(2, p, q).unwrap();
        assert!(common::close(ptm, dep, 16.0));
    }
    for n in [0, 5, usize::MAX] {
        assert!(matches!(
            pauli_diagonal_diamond::<T>(n, &[]),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            pauli_channel_diamond::<T>(n, &[], &[]),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}

#[test]
fn route_p_f64() {
    properties::<f64>();
}

#[test]
fn route_p_f32() {
    properties::<f32>();
}

fn evaluate<T: Float>(name: &str, i: &[usize], a: &[T]) -> T {
    match name {
        "pauli_diagonal_diamond" => pauli_diagonal_diamond(i[0], a),
        "pauli_channel_diamond" => {
            let (p, q) = common::split(a, 4_usize.pow(u32::try_from(i[0]).unwrap()));
            pauli_channel_diamond(i[0], p, q)
        }
        "qubit_ptm_diamond" => {
            let (x, y) = common::split(a, 3);
            qubit_ptm_diamond(x, y)
        }
        _ => depolarizing_diamond(i[0], a[0], a[1]),
    }
    .unwrap()
}

#[test]
fn f32_agrees_with_f64() {
    let t = common::Table::read::<f32>();
    let (f, e, i, a) = (
        t.col("function"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let names = [
        "pauli_diagonal_diamond",
        "pauli_channel_diamond",
        "qubit_ptm_diamond",
        "depolarizing_diamond",
    ];
    let mut counts = [0; 4];
    for row in t.rows.iter().filter(|r| r[e] == "-") {
        if let Some(k) = names.iter().position(|name| *name == row[f]) {
            let ints = common::ints(&row[i]);
            let x32 = common::args::<f32>(&row[a]);
            let x64 = common::args::<f64>(&row[a]);
            let y32 = evaluate(names[k], &ints, &x32).to_f64();
            let y64 = evaluate(names[k], &ints, &x64);
            assert!(common::within(
                (y32 - y64).abs(),
                64.0 * common::eps::<f32>() * y64.abs().max(1.0)
            ));
            counts[k] += 1;
        }
    }
    assert_eq!(counts, [6, 6, 8, 8]);
}

#[test]
fn errors_name_first_bad_argument_and_check_ranges() {
    assert!(matches!(
        pauli_channel_diamond(1, &[f64::NAN; 4], &[]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    for bad in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert!(matches!(
            pauli_channel_diamond(1, &[bad; 4], &[0.0; 4]),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(matches!(
            pauli_channel_diamond(1, &[0.0; 4], &[bad; 4]),
            Err(Error::InvalidInput { name: "q", .. })
        ));
    }
    assert!(matches!(
        qubit_ptm_diamond(&[f64::NAN; 3], &[]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        qubit_ptm_diamond(&[0.0; 3], &[f64::INFINITY; 3]),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        depolarizing_diamond(0, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        depolarizing_diamond(2, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        depolarizing_diamond(2, 0.0, f64::NAN),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert_eq!(
        depolarizing_diamond(1, -2.0_f64, 3.0).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}
