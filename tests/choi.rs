//! Tests of Choi matrices: the replay of every fixture row with the routes O and X, and the
//! route P properties (Hermitian positive semidefinite Choi, trace preservation, the two
//! unitary forms, a short output, f32 against f64).

#[cfg(test)]
mod common;

use ricemath_diamond::choi::{choi_from_kraus, choi_of_unitary, choi_output_trace};
use ricemath_diamond::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let a = common::replay::<T, _>("choi_from_kraus", |_, i, a| {
        let n = i[0] * i[1];
        let mut out = common::zeros(n * n);
        choi_from_kraus(i[0], i[1], &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    let b = common::replay::<T, _>("choi_of_unitary", |_, i, a| {
        let d = i[0];
        let mut out = common::zeros(d.pow(4));
        choi_of_unitary(d, &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    let c = common::replay::<T, _>("choi_output_trace", |_, i, a| {
        let mut out = common::zeros(i[0] * i[0]);
        choi_output_trace(i[0], i[1], &common::cm(a), &mut out)?;
        Ok(common::flat(&out))
    });
    [
        (a.rows, a.error_rows),
        (b.rows, b.error_rows),
        (c.rows, c.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(15, 6), (7, 2), (13, 3)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(15, 6), (7, 2), (13, 3)]);
}

/// A Hermitian matrix whose entries come from `seed`, then its eigenvectors.
fn kraus_from_eigen(seed: f64, d: usize) -> Vec<Complex<f64>> {
    let mut h = vec![Complex::zero(); d * d];
    for i in 0..d {
        for j in 0..=i {
            let re = seed + f64::from(u32::try_from(i + j).unwrap());
            let im = if i == j {
                0.0
            } else {
                seed * f64::from(u32::try_from(i).unwrap())
            };
            h[i * d + j] = Complex::new(re, im);
            h[j * d + i] = Complex::new(re, -im);
        }
    }
    let mut values = vec![0.0; d];
    let mut vectors = vec![Complex::zero(); d * d];
    ricemath_diamond::hermitian_eigen(d, &h, &mut values, &mut vectors).unwrap();
    vectors
}

/// Route P: `J` of a Kraus set is Hermitian within 16 eps and its eigenvalues are at least
/// `-64 D eps` times `max(1, max |J|)`.
fn assert_hermitian_psd(d_in: usize, d_out: usize, kraus: &[Complex<f64>]) {
    let big = d_in * d_out;
    let mut j = common::zeros(big * big);
    choi_from_kraus(d_in, d_out, kraus, &mut j).unwrap();
    let mut scale = 1.0_f64;
    for z in j.iter().take(big * big) {
        scale = scale.max(z.re.abs()).max(z.im.abs());
    }
    let herm = 16.0 * common::eps::<f64>() * scale;
    for r in 0..big {
        for c in 0..big {
            let diff = j[r * big + c] - j[c * big + r].conj();
            assert!(
                common::within(diff.re.abs(), herm) && common::within(diff.im.abs(), herm),
                "not Hermitian at {r},{c}"
            );
        }
    }
    let mut values = vec![0.0; big];
    ricemath_diamond::hermitian_eigenvalues(big, &j, &mut values).unwrap();
    let floor = -64.0 * f64::from(u32::try_from(big).unwrap()) * common::eps::<f64>() * scale;
    for v in &values {
        assert!(common::within(floor, *v) || *v >= floor, "{v} < {floor}");
    }
}

/// Route P: three Kraus sets from `hermitian_eigen` of a seeded matrix give a Hermitian
/// positive semidefinite Choi matrix.
#[test]
fn choi_of_random_kraus_is_hermitian_psd() {
    let one = kraus_from_eigen(0.5, 2);
    assert_hermitian_psd(2, 2, &one);
    let four = kraus_from_eigen(1.5, 4);
    assert_hermitian_psd(2, 2, &four);
    let qutrit = kraus_from_eigen(2.5, 3);
    assert_hermitian_psd(3, 3, &qutrit);
}

/// `sqrt(p) P` for the Pauli channel with probabilities `1/2`, `1/4`, `1/8`, `1/8`.
fn pauli_kraus<T: Float>() -> Vec<Complex<T>> {
    let s_i = T::HALF.sqrt();
    let s_x = T::HALF;
    let s_yz = (T::ONE / T::from_u32(8)).sqrt();
    let z = Complex::zero();
    vec![
        Complex::real(s_i),
        z,
        z,
        Complex::real(s_i),
        z,
        Complex::real(s_x),
        Complex::real(s_x),
        z,
        z,
        Complex::new(T::ZERO, -s_yz),
        Complex::new(T::ZERO, s_yz),
        z,
        Complex::real(s_yz),
        z,
        z,
        Complex::real(-s_yz),
    ]
}

fn pauli_trace_is_identity<T: Float>() {
    let mut j = common::zeros(16);
    choi_from_kraus(2, 2, &pauli_kraus::<T>(), &mut j).unwrap();
    let mut tr = common::zeros(4);
    choi_output_trace(2, 2, &j, &mut tr).unwrap();
    let want = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    for (entry, w) in tr.iter().zip(want) {
        assert!(common::close(entry.re, w, 8.0), "{}", entry.re);
        assert!(common::close(entry.im, T::ZERO, 8.0), "{}", entry.im);
    }
}

/// Route P: the output partial trace of the Pauli channel is `I` within 8 eps.
#[test]
fn pauli_channel_output_trace_is_identity() {
    pauli_trace_is_identity::<f64>();
    pauli_trace_is_identity::<f32>();
}

fn same_bits<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(p, q)| {
            p.re.to_f64().to_bits() == q.re.to_f64().to_bits()
                && p.im.to_f64().to_bits() == q.im.to_f64().to_bits()
        })
}

fn assert_one_unitary_matches<T: Float>(u: &[Complex<T>], d: usize) {
    let mut from_kraus = common::zeros(d.pow(4));
    let mut from_unitary = common::zeros(d.pow(4));
    choi_from_kraus(d, d, u, &mut from_kraus).unwrap();
    choi_of_unitary(d, u, &mut from_unitary).unwrap();
    assert!(same_bits(&from_kraus, &from_unitary));
}

fn unitary_gates<T: Float>() {
    let (z, o) = (Complex::zero(), Complex::one());
    assert_one_unitary_matches::<T>(&[o], 1);
    assert_one_unitary_matches::<T>(&[o, z, z, o], 2);
    assert_one_unitary_matches::<T>(&[z, o, o, z], 2);
    assert_one_unitary_matches::<T>(
        &[
            z,
            Complex::new(T::ZERO, -T::ONE),
            Complex::new(T::ZERO, T::ONE),
            z,
        ],
        2,
    );
    assert_one_unitary_matches::<T>(&[o, z, z, Complex::real(-T::ONE)], 2);
    let s = T::HALF.sqrt();
    assert_one_unitary_matches::<T>(
        &[
            Complex::real(s),
            Complex::real(s),
            Complex::real(s),
            Complex::real(-s),
        ],
        2,
    );
}

/// Route P: `choi_from_kraus` of one unitary equals `choi_of_unitary` by bits.
#[test]
fn kraus_of_one_unitary_matches_by_bits() {
    unitary_gates::<f64>();
    unitary_gates::<f32>();
    let u = kraus_from_eigen(0.25, 2);
    assert_one_unitary_matches(&u, 2);
}

/// Route P: an output slice that is too short is `InvalidInput` named `out`.
#[test]
fn short_output_names_out() {
    let u = [Complex::<f64>::one()];
    let mut short: [Complex<f64>; 0] = [];
    assert!(matches!(
        choi_from_kraus(1, 1, &u, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        choi_of_unitary(1, &u, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        choi_output_trace(1, 1, &u, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let id = [
        Complex::<f64>::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::one(),
    ];
    let mut one = [Complex::<f64>::zero()];
    assert!(matches!(
        choi_of_unitary(2, &id, &mut one),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

fn evaluated<T: Float>(name: &str, ints: &[usize], args: &[T]) -> Vec<f64> {
    let flat = match name {
        "choi_from_kraus" => {
            let n = ints[0] * ints[1];
            let mut out = common::zeros(n * n);
            choi_from_kraus(ints[0], ints[1], &common::cm(args), &mut out).unwrap();
            common::flat(&out)
        }
        "choi_of_unitary" => {
            let d = ints[0];
            let mut out = common::zeros(d.pow(4));
            choi_of_unitary(d, &common::cm(args), &mut out).unwrap();
            common::flat(&out)
        }
        "choi_output_trace" => {
            let mut out = common::zeros(ints[0] * ints[0]);
            choi_output_trace(ints[0], ints[1], &common::cm(args), &mut out).unwrap();
            common::flat(&out)
        }
        _ => panic!("not a choi function"),
    };
    flat.iter().map(|v| v.to_f64()).collect()
}

/// Route P: f32 agrees with f64 within 64 eps of f32 on every value row.
#[test]
fn f32_agrees_with_f64() {
    let t = common::Table::read::<f64>();
    let (f, e, ci, ca) = (
        t.col("function"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let names = ["choi_from_kraus", "choi_of_unitary", "choi_output_trace"];
    let mut n = 0_usize;
    for r in t
        .rows
        .iter()
        .filter(|r| names.contains(&r[f].as_str()) && r[e] == "-")
    {
        let ints = common::ints(&r[ci]);
        let y32 = evaluated(&r[f], &ints, &common::args::<f32>(&r[ca]));
        let y64 = evaluated(&r[f], &ints, &common::args::<f64>(&r[ca]));
        let scale = common::args::<f64>(&r[ca])
            .iter()
            .fold(1.0_f64, |m, v| m.max(v.abs()));
        for (p, q) in y32.iter().zip(&y64) {
            assert!(
                common::within(
                    (p - q).abs(),
                    64.0 * common::eps::<f32>() * scale.max(q.abs())
                ),
                "{} {} {p} {q}",
                r[f],
                r[ci]
            );
        }
        n += 1;
    }
    assert_eq!(n, 24);
}
