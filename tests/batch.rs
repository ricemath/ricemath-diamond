//! Each lane of a batch function has the bits or the error of the scalar function.

mod common;

use ricemath_diamond::batch::{
    batch_kernel, dephasing_diamond_batch, depolarizing_diamond_batch,
    depolarizing_discrimination_batch,
};
use ricemath_diamond::discrim::depolarizing_discrimination;
use ricemath_diamond::pauli::{dephasing_diamond, depolarizing_diamond};
use ricemath_diamond::{BatchError, Error, Float};

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (x, y) => x == y,
    }
}

fn check_lanes<T: Float>(d: usize, p: &[T], q: &[T]) {
    let n = p.len();
    let half = T::ONE / (T::ONE + T::ONE);
    let mut out = vec![Ok(T::ZERO); n];
    depolarizing_diamond_batch(d, p, q, &mut out).unwrap();
    for i in 0..n {
        assert!(same(out[i], depolarizing_diamond(d, p[i], q[i])), "dep {i}");
    }
    dephasing_diamond_batch(d, p, q, &mut out).unwrap();
    for i in 0..n {
        assert!(same(out[i], dephasing_diamond(d, p[i], q[i])), "deph {i}");
    }
    depolarizing_discrimination_batch(half, d, p, q, &mut out).unwrap();
    for i in 0..n {
        assert!(
            same(out[i], depolarizing_discrimination(half, d, p[i], q[i])),
            "disc {i}"
        );
    }
}

fn fixture_rows<T: Float>() {
    let t = common::Table::read::<T>();
    let (cf, ci, ca) = (t.col("function"), t.col("ints"), t.col("args"));
    let mut rows = 0;
    for r in t.rows.iter().filter(|r| r[cf] == "depolarizing_diamond") {
        let a = common::args::<T>(&r[ca]);
        let d = common::ints(&r[ci])[0];
        check_lanes(d, &a[..1], &a[1..2]);
        rows += 1;
    }
    assert!(rows > 0);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

#[test]
fn lane_counts() {
    for n in [0_usize, 1, 63, 64, 65, 200] {
        let k = |i: usize, m: u8| u8::try_from(i % usize::from(m)).unwrap();
        let p: Vec<f64> = (0..n).map(|i| f64::from(k(i, 7)) / 7.0).collect();
        let q: Vec<f64> = (0..n).map(|i| f64::from(k(i, 5)) / 5.0).collect();
        check_lanes(3, &p, &q);
        let p32: Vec<f32> = (0..n).map(|i| f32::from(k(i, 7)) / 7.0).collect();
        let q32: Vec<f32> = (0..n).map(|i| f32::from(k(i, 5)) / 5.0).collect();
        check_lanes(3, &p32, &q32);
    }
}

#[test]
fn bad_lane_only() {
    let mut p = vec![0.25_f64; 70];
    let q = vec![0.5_f64; 70];
    p[3] = f64::NAN;
    p[66] = f64::INFINITY;
    check_lanes(2, &p, &q);
    let mut out = vec![Ok(0.0_f64); 70];
    depolarizing_diamond_batch(2, &p, &q, &mut out).unwrap();
    assert_eq!(out.iter().filter(|r| r.is_err()).count(), 2);
    // An invalid dimension fails every lane in the same way as the scalar function.
    check_lanes(0, &p[..5], &q[..5]);
}

#[test]
fn length_errors_write_nothing() {
    let sentinel = Ok(-1.0_f64);
    let mut out = [sentinel; 3];
    let want = BatchError::LengthMismatch { p: 2, q: 3, out: 3 };
    assert_eq!(
        depolarizing_diamond_batch(2, &[0.0; 2], &[0.0; 3], &mut out),
        Err(want)
    );
    assert_eq!(
        dephasing_diamond_batch(2, &[0.0; 2], &[0.0; 3], &mut out),
        Err(want)
    );
    assert_eq!(
        depolarizing_discrimination_batch(0.5, 2, &[0.0; 2], &[0.0; 3], &mut out),
        Err(want)
    );
    let short = BatchError::LengthMismatch { p: 3, q: 3, out: 3 };
    assert_ne!(short, want);
    let mut small = [sentinel; 2];
    assert!(depolarizing_diamond_batch(2, &[0.0; 3], &[0.0; 3], &mut small).is_err());
    assert_eq!(out, [sentinel; 3]);
    assert_eq!(small, [sentinel; 2]);
}

#[test]
fn kernel_name() {
    assert!(["scalar", "avx2"].contains(&batch_kernel()));
}

/// Both kernels: the results of the default kernel and of the forced scalar kernel have equal
/// bits, also for bad lanes. One test, so no other test sees the hook change.
#[test]
fn kernels_have_equal_bits() {
    let n = 203;
    let k = |i: usize, m: u8| u8::try_from(i % usize::from(m)).unwrap();
    let mut p: Vec<f64> = (0..n).map(|i| f64::from(k(i, 11)) / 11.0).collect();
    let mut q: Vec<f64> = (0..n).map(|i| f64::from(k(i, 13)) / 13.0).collect();
    p[5] = f64::NAN;
    q[70] = 2.0;
    p[130] = -0.5;
    let (p32, q32): (Vec<f32>, Vec<f32>) = (
        p.iter().map(|&v| <f32 as Float>::from_f64(v)).collect(),
        q.iter().map(|&v| <f32 as Float>::from_f64(v)).collect(),
    );
    let run = |force: bool| {
        ricemath_diamond::batch::force_scalar_kernel(force);
        let mut o = (
            vec![Ok(0.0_f64); n],
            vec![Ok(0.0_f64); n],
            vec![Ok(0.0_f64); n],
        );
        let mut o32 = (
            vec![Ok(0.0_f32); n],
            vec![Ok(0.0_f32); n],
            vec![Ok(0.0_f32); n],
        );
        for d in [0_usize, 1, 3] {
            depolarizing_diamond_batch(d, &p, &q, &mut o.0).unwrap();
            dephasing_diamond_batch(d, &p, &q, &mut o.1).unwrap();
            depolarizing_discrimination_batch(0.3, d, &p, &q, &mut o.2).unwrap();
            depolarizing_diamond_batch(d, &p32, &q32, &mut o32.0).unwrap();
            dephasing_diamond_batch(d, &p32, &q32, &mut o32.1).unwrap();
            depolarizing_discrimination_batch(0.3, d, &p32, &q32, &mut o32.2).unwrap();
        }
        (o, o32, batch_kernel())
    };
    let (a, a32, name) = run(false);
    let (s, s32, forced) = run(true);
    ricemath_diamond::batch::force_scalar_kernel(false);
    assert_eq!(forced, "scalar");
    if cfg!(all(
        feature = "simd",
        target_arch = "x86_64",
        feature = "std"
    )) && std::is_x86_feature_detected!("avx2")
    {
        assert_eq!(name, "avx2");
    }
    for i in 0..n {
        for (x, y) in [(a.0[i], s.0[i]), (a.1[i], s.1[i]), (a.2[i], s.2[i])] {
            assert!(same(x, y), "f64 lane {i}");
        }
        for (x, y) in [
            (a32.0[i], s32.0[i]),
            (a32.1[i], s32.1[i]),
            (a32.2[i], s32.2[i]),
        ] {
            assert!(same(x, y), "f32 lane {i}");
        }
    }
}
