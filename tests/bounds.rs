//! Fixture replay and route P properties for Choi diamond bounds.
#[cfg(test)]
mod common;

use ricemath_diamond::bounds::{diamond_bounds, diamond_distance_bounds};
use ricemath_diamond::unitary::unitary_diamond_from_phases;
use ricemath_diamond::{Complex, DiamondBounds, Error, Float};

fn evaluate<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<DiamondBounds<T>, Error> {
    if name == "diamond_bounds" {
        diamond_bounds(i[0], i[1], &common::cm(a))
    } else {
        let n = i[0] * i[1];
        let (j1, j2) = common::split(a, 2 * n * n);
        diamond_distance_bounds(i[0], i[1], &common::cm(j1), &common::cm(j2))
    }
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let r = common::replay::<T, _>("diamond_bounds", |_, i, a| {
        let b = diamond_bounds(i[0], i[1], &common::cm(a))?;
        Ok(vec![b.lower, b.upper])
    });
    let s = common::replay::<T, _>("diamond_distance_bounds", |_, i, a| {
        let n = i[0] * i[1];
        let (j1, j2) = common::split(a, 2 * n * n);
        let b = diamond_distance_bounds(i[0], i[1], &common::cm(j1), &common::cm(j2))?;
        Ok(vec![b.lower, b.upper])
    });
    [(r.rows, r.error_rows), (s.rows, s.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(19, 4), (16, 5)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(19, 4), (16, 5)]);
}

fn ordered_and_exact<T: Float>() {
    let t = common::Table::read::<T>();
    let (f, e, a, i, c, k, s) = (
        t.col("function"),
        t.col("error"),
        t.col("args"),
        t.col("ints"),
        t.col("case"),
        t.col("k"),
        t.col("scale"),
    );
    let mut counts = [0, 0];
    for r in t.rows.iter().filter(|r| {
        matches!(r[f].as_str(), "diamond_bounds" | "diamond_distance_bounds") && r[e] == "-"
    }) {
        let b = evaluate(&r[f], &common::ints(&r[i]), &common::args::<T>(&r[a])).unwrap();
        assert!(b.lower <= b.upper);
        counts[0] += 1;
        if r[c] == "pauli" || common::ints(&r[i])[0] == 1 {
            assert!(common::within(
                (b.upper - b.lower).to_f64(),
                common::num(&r[k]) * common::eps::<T>() * common::num(&r[s])
            ));
            counts[1] += 1;
        }
    }
    assert_eq!(counts[0], 26);
    assert!(counts[1] >= 3);
}

#[test]
fn ordered_bounds_and_exact_cases() {
    ordered_and_exact::<f64>();
    ordered_and_exact::<f32>();
}

// C5: J[(i d_out + a), (j d_out + b)] = U[a,i] conj(U[b,j]).
fn diagonal_choi<T: Float>(t: T) -> Vec<Complex<T>> {
    let u = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::new(t.cos(), t.sin()),
    ];
    let mut j = common::zeros(16);
    for i in 0..2 {
        for a in 0..2 {
            for k in 0..2 {
                for b in 0..2 {
                    j[(i * 2 + a) * 4 + k * 2 + b] = u[a * 2 + i] * u[b * 2 + k].conj();
                }
            }
        }
    }
    j
}

fn unitary_enclosure<T: Float>() {
    let id = diagonal_choi(T::ZERO);
    for t in [0.5, 2.0, 3.0].map(T::from_f64) {
        let b = diamond_distance_bounds(2, 2, &id, &diagonal_choi(t)).unwrap();
        let exact = unitary_diamond_from_phases(&[T::ZERO, t]).unwrap();
        let tol = T::from_u32(64) * T::EPSILON;
        assert!(b.lower <= exact + tol && exact <= b.upper + tol);
    }
}

#[test]
fn encloses_unitary_distance() {
    unitary_enclosure::<f64>();
    unitary_enclosure::<f32>();
}

#[test]
fn difference_agrees_by_bits() {
    let t = common::Table::read::<f64>();
    let (f, e, a, i) = (
        t.col("function"),
        t.col("error"),
        t.col("args"),
        t.col("ints"),
    );
    let mut count = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| r[f] == "diamond_distance_bounds" && r[e] == "-")
        .take(3)
    {
        let dims = common::ints(&r[i]);
        let args = common::args::<f64>(&r[a]);
        let (j1, j2) = common::split(&args, 2 * (dims[0] * dims[1]).pow(2));
        let (j1, j2) = (common::cm(j1), common::cm(j2));
        let diff: Vec<_> = j1.iter().zip(&j2).map(|(&x, &y)| x - y).collect();
        let b = diamond_distance_bounds(dims[0], dims[1], &j1, &j2).unwrap();
        let c = diamond_bounds(dims[0], dims[1], &diff).unwrap();
        assert_eq!(
            [b.lower.to_bits(), b.upper.to_bits()],
            [c.lower.to_bits(), c.upper.to_bits()]
        );
        count += 1;
    }
    assert_eq!(count, 3);
}

#[test]
fn dimension_and_argument_order() {
    let bad = [Complex::new(f64::NAN, 0.0)];
    for result in [
        diamond_bounds(4, 8, &bad),
        diamond_distance_bounds(4, 8, &bad, &bad),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "d_out", .. })
        ));
    }
    assert!(matches!(
        diamond_bounds(0, 0, &bad),
        Err(Error::InvalidInput { name: "d_in", .. })
    ));
    assert!(matches!(
        diamond_distance_bounds(1, 1, &bad, &[]),
        Err(Error::InvalidInput { name: "j1", .. })
    ));
}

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
        matches!(r[f].as_str(), "diamond_bounds" | "diamond_distance_bounds") && r[e] == "-"
    }) {
        let dims = common::ints(&r[i]);
        let b = evaluate(&r[f], &dims, &common::args::<f32>(&r[a])).unwrap();
        let c = evaluate(&r[f], &dims, &common::args::<f64>(&r[a])).unwrap();
        let bound = 128.0 * common::eps::<f32>() * common::num(&r[s]);
        assert!(common::within((b.lower.to_f64() - c.lower).abs(), bound));
        assert!(common::within((b.upper.to_f64() - c.upper).abs(), bound));
        count += 1;
    }
    assert_eq!(count, 26);
}
