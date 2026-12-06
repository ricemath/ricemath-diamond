//! Tests of the Pauli twirl and the average gate fidelity: replay of every fixture row
//! (routes O and X) and the route P properties.

#[cfg(test)]
mod common;

use ricemath_diamond::twirl::{average_gate_fidelity, pauli_twirl};
use ricemath_diamond::{Complex, Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("pauli_twirl", |_, i, a| {
        let n = i[0];
        let mut out = vec![T::ZERO; 16];
        pauli_twirl(n, &common::cm(a), &mut out)?;
        out.truncate(4_usize.pow(u32::try_from(n).unwrap()));
        Ok(out)
    });
    assert_eq!((r.rows, r.error_rows), (11, 4));
    let r = common::replay::<T, _>("average_gate_fidelity", |_, i, a| {
        average_gate_fidelity(i[0], &common::cm(a)).map(|v| vec![v])
    });
    assert_eq!((r.rows, r.error_rows), (10, 3));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Calls `body` for every value row of `function` (and of `case`, when set). Returns the count.
fn each_value<T: Float>(
    function: &str,
    case: Option<&str>,
    mut body: impl FnMut(&[usize], &[T]),
) -> usize {
    let t = common::Table::read::<T>();
    let (cf, cc, ce, ci, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let mut n = 0;
    for row in &t.rows {
        if row[cf] != function || row[ce] != "-" {
            continue;
        }
        if case.is_some_and(|want| row[cc] != want) {
            continue;
        }
        let ints = common::ints(&row[ci]);
        let args = common::args::<T>(&row[ca]);
        body(&ints, &args);
        n += 1;
    }
    n
}

fn twirl_of<T: Float>(n: usize, args: &[T]) -> Vec<T> {
    let mut out = vec![T::ZERO; 16];
    pauli_twirl(n, &common::cm(args), &mut out).unwrap();
    out.truncate(4_usize.pow(u32::try_from(n).unwrap()));
    out
}

/// Route P: raw twirls preserve trace; normalized generic channels sum to 1 within 16 eps.
fn assert_generic_normalization<T: Float>() {
    let count = each_value::<T>("pauli_twirl", Some("generic"), |ints, args| {
        let d = 1_usize << ints[0];
        let dim = d * d;
        let mut j = common::cm(args);
        let trace = (0..dim).fold(T::ZERO, |sum, k| sum + j[k * dim + k].re);
        let mass = trace / T::from_usize(d);
        let mut out = vec![T::ZERO; dim];
        pauli_twirl(ints[0], &j, &mut out).unwrap();
        let sum = out.iter().copied().fold(T::ZERO, |sum, p| sum + p);
        assert!(
            common::close(sum, mass, 16.0),
            "raw n={} sum={sum} mass={mass}",
            ints[0]
        );

        // Fixtures store f32-rounded entries, so their trace need not equal d in f64.
        // Normalize a local copy to test the unit-trace premise without changing fixtures.
        assert!(mass > T::ZERO);
        for entry in &mut j {
            *entry = entry.scale(T::ONE / mass);
        }
        pauli_twirl(ints[0], &j, &mut out).unwrap();
        let sum = out.iter().copied().fold(T::ZERO, |sum, p| sum + p);
        assert!(
            common::close(sum, T::ONE, 16.0),
            "normalized n={} sum={sum}",
            ints[0]
        );
    });
    assert_eq!(count, 2);
}

#[test]
fn generic_twirl_sums_to_one() {
    assert_generic_normalization::<f64>();
    assert_generic_normalization::<f32>();
}

/// Row-major `I, X, Y, Z`. `Y = [[0, -i], [i, 0]]`.
fn qubit_paulis<T: Float>() -> [[Complex<T>; 4]; 4] {
    let (z, o) = (Complex::<T>::zero(), Complex::one());
    let i = Complex::new(T::ZERO, T::ONE);
    [[o, z, z, o], [z, o, o, z], [z, -i, i, z], [o, z, z, -o]]
}

/// Choi matrix of the one-qubit Pauli channel with probabilities `p` (index `i * d + a`).
fn choi_pauli<T: Float>(p: &[T; 4]) -> [Complex<T>; 16] {
    let paulis = qubit_paulis::<T>();
    let mut j = [Complex::<T>::zero(); 16];
    for (m, &prob) in p.iter().enumerate() {
        let mut v = [Complex::<T>::zero(); 4];
        for i in 0..2 {
            for a in 0..2 {
                v[i * 2 + a] = paulis[m][a * 2 + i];
            }
        }
        for x in 0..4 {
            for y in 0..4 {
                j[x * 4 + y] = j[x * 4 + y] + (v[x] * v[y].conj()).scale(prob);
            }
        }
    }
    j
}

/// `out` of `pauli_twirl` matches the probabilities that built the Choi matrix, within 8 eps.
fn assert_channel_probs<T: Float>(probs: [T; 4]) {
    let mut out = [T::ZERO; 4];
    pauli_twirl(1, &choi_pauli(&probs), &mut out).unwrap();
    for (got, want) in out.into_iter().zip(probs) {
        assert!(common::close(got, want, 8.0), "{got} vs {want}");
    }
}

/// Route P: the twirl of the Pauli channel `[1/2, 1/4, 1/8, 1/8]` returns those probabilities.
#[test]
fn pauli_channel_twirl_returns_its_probabilities() {
    let eighth = f64::from(1_u32) / 8.0;
    let probs = [0.5_f64, 0.25, eighth, eighth];
    assert_channel_probs(probs);
    assert_channel_probs(probs.map(f32::from_f64));
}

/// Route P: for every value row with `n = 1`, the fidelity is `(2 p_I + 1) / 3` within 8 eps.
#[test]
fn fidelity_matches_identity_probability() {
    let run = |count| assert_eq!(count, 7);
    let mut checked = 0;
    run(each_value::<f64>("pauli_twirl", None, |ints, args| {
        if ints[0] != 1 {
            return;
        }
        checked += 1;
        let j = common::cm(args);
        let mut out = [0.0_f64; 4];
        pauli_twirl(1, &j, &mut out).unwrap();
        let got = average_gate_fidelity(2, &j).unwrap();
        let want = (2.0 * out[0] + 1.0) / 3.0;
        assert!(common::close(got, want, 8.0), "{got} vs {want}");
    }));
    assert_eq!(checked, 5);
    checked = 0;
    run(each_value::<f32>("pauli_twirl", None, |ints, args| {
        if ints[0] != 1 {
            return;
        }
        checked += 1;
        let j = common::cm(args);
        let mut out = [0.0_f32; 4];
        pauli_twirl(1, &j, &mut out).unwrap();
        let got = average_gate_fidelity(2, &j).unwrap();
        let two = f32::from_usize(2);
        let want = (two * out[0] + 1.0) / (two + 1.0);
        assert!(common::close(got, want, 8.0), "{got} vs {want}");
    }));
    assert_eq!(checked, 5);
}

/// Choi matrix of the identity channel: `J[(i d + i), (k d + k)] = 1`.
fn identity_choi<T: Float>(d: usize) -> Vec<Complex<T>> {
    let dim = d * d;
    let mut j = vec![Complex::<T>::zero(); dim * dim];
    for i in 0..d {
        for k in 0..d {
            j[(i * d + i) * dim + (k * d + k)] = Complex::one();
        }
    }
    j
}

/// Route P: the identity channel has average gate fidelity 1 within 8 eps, for `d` in `1..=4`.
#[test]
fn identity_fidelity_is_one() {
    for d in 1..=4 {
        let f64 = average_gate_fidelity(d, &identity_choi::<f64>(d)).unwrap();
        assert!(common::close(f64, 1.0, 8.0), "d={d} f={f64}");
        let f32 = average_gate_fidelity(d, &identity_choi::<f32>(d)).unwrap();
        assert!(common::close(f32, 1.0, 8.0), "d={d} f={f32}");
    }
}

/// Route P: `out` shorter than `4^n` is `InvalidInput` named `out`.
#[test]
fn short_out_is_invalid_input() {
    let j1 = [Complex::<f64>::zero(); 16];
    let mut short = [0.0_f64; 3];
    assert!(matches!(
        pauli_twirl(1, &j1, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let j2 = vec![Complex::<f64>::zero(); 256];
    let mut shorter = [0.0_f64; 15];
    assert!(matches!(
        pauli_twirl(2, &j2, &mut shorter),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut empty = [0.0_f64; 0];
    assert!(matches!(
        pauli_twirl(1, &j1, &mut empty),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}

/// Route P: f32 agrees with f64 within 64 eps of f32 on every value row.
#[test]
fn f32_agrees_with_f64() {
    let bound = |scale: f64| 64.0 * common::eps::<f32>() * scale.max(1.0);
    let n = each_value::<f64>("pauli_twirl", None, |ints, args| {
        let width = 4_usize.pow(u32::try_from(ints[0]).unwrap());
        let y64 = twirl_of::<f64>(ints[0], args);
        let a32: Vec<f32> = args.iter().copied().map(<f32 as Float>::from_f64).collect();
        let y32 = twirl_of::<f32>(ints[0], &a32);
        for k in 0..width {
            let (a, b) = (y32[k].to_f64(), y64[k]);
            assert!(common::within((a - b).abs(), bound(b.abs())), "{a} vs {b}");
        }
    });
    assert_eq!(n, 7);
    let n = each_value::<f64>("average_gate_fidelity", None, |ints, args| {
        let j64 = common::cm(args);
        let a32: Vec<f32> = args.iter().copied().map(<f32 as Float>::from_f64).collect();
        let y64 = average_gate_fidelity(ints[0], &j64).unwrap();
        let y32 = average_gate_fidelity(ints[0], &common::cm(&a32)).unwrap();
        assert!(
            common::within((y32.to_f64() - y64).abs(), bound(y64.abs())),
            "{y32} vs {y64}"
        );
    });
    assert_eq!(n, 7);
}
