//! The SIMD kernel and the scalar kernel give the same bits (needs the feature `simd`).
#![cfg(feature = "simd")]

use ricemath_diamond::batch::{
    batch_kernel, dephasing_diamond_batch, depolarizing_diamond_batch,
    depolarizing_discrimination_batch, force_scalar_kernel,
};
#[cfg(test)]
mod common;

use ricemath_diamond::{Error, Float};

fn lanes<T: Float>(n: usize, seed: u64) -> (Vec<T>, Vec<T>) {
    let mut s = seed;
    let odd = [f64::NAN, f64::INFINITY, -0.0, 1.5, -0.25, 1.0, 0.0];
    let mut all: Vec<f64> = (0..2 * n)
        .map(|i| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let bits = u32::try_from(s >> 32).unwrap_or(0);
            let pick = usize::try_from(s % 7).unwrap_or(0);
            match (i % 11 == 7, odd.get(pick)) {
                (true, Some(&v)) => v,
                _ => f64::from(bits) / 4_294_967_296.0,
            }
        })
        .collect();
    let q = all.split_off(n);
    (
        all.into_iter().map(T::from_f64).collect(),
        q.into_iter().map(T::from_f64).collect(),
    )
}

type Out<T> = Vec<Result<T, Error>>;

fn run<T: Float>(d: usize, prior: T, p: &[T], q: &[T]) -> [Out<T>; 3] {
    let n = p.len();
    let mut a = vec![Ok(T::ZERO); n];
    let mut b = a.clone();
    let mut c = a.clone();
    depolarizing_diamond_batch(d, p, q, &mut a).unwrap();
    dephasing_diamond_batch(d, p, q, &mut b).unwrap();
    depolarizing_discrimination_batch(prior, d, p, q, &mut c).unwrap();
    [a, b, c]
}

fn same<T: Float>(x: &Out<T>, y: &Out<T>) -> bool {
    x.len() == y.len()
        && x.iter().zip(y).all(|(a, b)| match (a, b) {
            (Ok(u), Ok(v)) => u.to_f64().to_bits() == v.to_f64().to_bits(),
            (u, v) => u == v,
        })
}

fn both<T: Float>() {
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 63, 64, 65, 130] {
        for d in [0, 1, 2, 4, 9_999] {
            for prior in [0.5, 0.25, 0.0, 1.0, 1.5] {
                let (p, q) = lanes::<T>(n, 0x9E37_79B9 + n as u64);
                let prior = T::from_f64(prior);
                force_scalar_kernel(true);
                let scalar = run(d, prior, &p, &q);
                force_scalar_kernel(false);
                let fast = run(d, prior, &p, &q);
                for (x, y) in scalar.iter().zip(&fast) {
                    assert!(same(x, y), "n {n} d {d}");
                }
            }
        }
    }
}

// Exercise full vectors with extreme values, signed zeros, subnormals and invalid lanes.
fn edges<T: Float>() {
    let values = [
        T::ZERO,
        -T::ZERO,
        T::ONE,
        T::MIN_POSITIVE,
        T::MAX,
        -T::MAX,
        T::from_f64(f64::from_bits(1)),
        T::from_f64(f64::from(f32::from_bits(1))),
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ];
    for a in values {
        for b in values {
            let p = [a; 17];
            let q = [b; 17];
            for d in [1, 3, 16] {
                force_scalar_kernel(true);
                let scalar = run(d, T::from_f64(0.3), &p, &q);
                force_scalar_kernel(false);
                let fast = run(d, T::from_f64(0.3), &p, &q);
                for (x, y) in scalar.iter().zip(&fast) {
                    assert!(same(x, y), "edge d {d} a {a:?} b {b:?}");
                }
            }
        }
    }
}

#[test]
fn kernels_have_equal_bits() {
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    force_scalar_kernel(false);
    #[cfg(target_arch = "x86_64")]
    let want = if std::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    #[cfg(target_arch = "aarch64")]
    let want = "neon";
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let want = "scalar";
    assert_eq!(batch_kernel(), want);
    both::<f64>();
    both::<f32>();
    edges::<f64>();
    edges::<f32>();
}
