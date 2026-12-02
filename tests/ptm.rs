//! Tests of the Pauli transfer matrix, the process fidelity and the unitarity: replay of the
//! rows of tests/data/ptm.tsv (routes O and X) and the route P properties.

#[cfg(test)]
mod common;

use ricemath_diamond::twirl::{pauli_transfer_matrix, pauli_twirl, process_fidelity, unitarity};
use ricemath_diamond::{Complex, Error, Float, average_gate_fidelity};

fn table<T: Float>() -> common::Table {
    if T::MANTISSA_DIGITS == 53 {
        common::Table::read_file("../data/ptm.tsv")
    } else {
        common::Table::read_file("../data/ptm_f32.tsv")
    }
}

/// Runs `body(ints, args, o)` for every value row of `function` (and `case`, when set).
fn each_value<T: Float>(
    function: &str,
    case: Option<&str>,
    mut body: impl FnMut(&[usize], &[T], &[f64]),
) -> usize {
    let t = table::<T>();
    let (cf, cc, ce, ci, ca, co) = (
        t.col("function"),
        t.col("case"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
        t.col("o"),
    );
    let mut count = 0;
    for row in &t.rows {
        if row[cf] != function || row[ce] != "-" || case.is_some_and(|c| row[cc] != c) {
            continue;
        }
        body(
            &common::ints(&row[ci]),
            &common::args::<T>(&row[ca]),
            &common::nums(&row[co]),
        );
        count += 1;
    }
    count
}

fn run<T: Float>(function: &str, ints: &[usize], args: &[T]) -> Result<Vec<T>, Error> {
    let j = common::cm(args);
    match function {
        "pauli_transfer_matrix" => {
            let mut out = vec![T::ZERO; 16_usize.pow(u32::try_from(ints[0]).unwrap())];
            pauli_transfer_matrix(ints[0], &j, &mut out)?;
            Ok(out)
        }
        "process_fidelity" => process_fidelity(ints[0], &j).map(|v| vec![v]),
        _ => unitarity(ints[0], &j).map(|v| vec![v]),
    }
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

/// Replays the rows of one function: returns (value rows, error rows).
fn replay_rows<T: Float>(function: &str) -> (usize, usize) {
    let t = table::<T>();
    let (cf, cc, ce, ci, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("error"),
        t.col("ints"),
        t.col("args"),
    );
    let (co, cs, ck, cx) = (t.col("o"), t.col("scale"), t.col("k"), t.col("x"));
    let (mut values, mut errors) = (0, 0);
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        let at = format!("{function} case={} ints={}", r[cc], r[ci]);
        let got = run::<T>(function, &common::ints(&r[ci]), &common::args::<T>(&r[ca]));
        if r[ce] != "-" {
            errors += 1;
            let want = r[ce].strip_prefix("InvalidInput:").unwrap();
            if !matches!(&got, Err(Error::InvalidInput { name, .. }) if *name == want) {
                failures.push(format!("{at}: expected {} got {got:?}", r[ce]));
            }
            continue;
        }
        values += 1;
        let Ok(y) = got else {
            failures.push(format!("{at}: unexpected error"));
            continue;
        };
        let y: Vec<f64> = y.iter().map(|v| v.to_f64()).collect();
        let o = common::nums(&r[co]);
        let bound = common::num(&r[ck]) * common::eps::<T>() * common::num(&r[cs]);
        if !common::within(max_diff(&y, &o), bound) {
            failures.push(format!(
                "{at}: route O error {:e} > {bound:e}",
                max_diff(&y, &o)
            ));
        }
        if r[cx] != "-" {
            let x = common::nums(&r[cx]);
            if !common::within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                failures.push(format!("{at}: route X error {:e}", max_diff(&y, &x)));
            }
        }
    }
    common::finish(&t.name, &failures);
    (values, errors)
}

fn replay_all<T: Float>() {
    assert_eq!(replay_rows::<T>("pauli_transfer_matrix"), (12, 5));
    assert_eq!(replay_rows::<T>("process_fidelity"), (8, 4));
    assert_eq!(replay_rows::<T>("unitarity"), (12, 5));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

/// Slack for the properties that need an exactly trace-preserving or unitary input: the rows
/// hold f32 roundings of the Choi matrix, so f64 sees an input error of about 2^-24.
fn slack<T: Float>(k: f64) -> f64 {
    if T::MANTISSA_DIGITS == 53 {
        k * 536_870_912.0
    } else {
        k
    }
}

fn ptm_of<T: Float>(n: usize, args: &[T]) -> Vec<T> {
    let mut out = vec![T::ZERO; 16_usize.pow(u32::try_from(n).unwrap())];
    pauli_transfer_matrix(n, &common::cm(args), &mut out).unwrap();
    out
}

fn identity_gives_identity<T: Float>() {
    let count = each_value::<T>(
        "pauli_transfer_matrix",
        Some("identity"),
        |ints, args, _| {
            let dim = 4_usize.pow(u32::try_from(ints[0]).unwrap());
            let r = ptm_of::<T>(ints[0], args);
            for p in 0..dim {
                for q in 0..dim {
                    let want = if p == q { 1.0 } else { 0.0 };
                    assert!(
                        common::close(r[p * dim + q], T::from_f64(want), 32.0),
                        "{p} {q}"
                    );
                }
            }
        },
    );
    assert_eq!(count, 2);
}

#[test]
fn route_p_identity_f64() {
    identity_gives_identity::<f64>();
}

#[test]
fn route_p_identity_f32() {
    identity_gives_identity::<f32>();
}

fn unitary_is_orthogonal<T: Float>() {
    let count = each_value::<T>("pauli_transfer_matrix", Some("unitary"), |ints, args, _| {
        let n = ints[0];
        let dim = 4_usize.pow(u32::try_from(n).unwrap());
        let r = ptm_of::<T>(n, args);
        for p in 0..dim {
            for q in 0..dim {
                let dot = (0..dim).fold(T::ZERO, |s, k| s + r[p * dim + k] * r[q * dim + k]);
                let want = if p == q { 1.0 } else { 0.0 };
                assert!(
                    common::close(dot, T::from_f64(want), slack::<T>(64.0)),
                    "{n} {p} {q}"
                );
            }
        }
        let u = unitarity(n, &common::cm(args)).unwrap();
        assert!(
            common::close(u, T::ONE, slack::<T>(64.0)),
            "unitarity {}",
            u.to_f64()
        );
    });
    assert_eq!(count, 2);
}

#[test]
fn route_p_unitary_f64() {
    unitary_is_orthogonal::<f64>();
}

#[test]
fn route_p_unitary_f32() {
    unitary_is_orthogonal::<f32>();
}

fn depolarizing_unitarity<T: Float>() {
    // The rows are (1 - p) rho + p I / d with p = 1/2.
    let count = each_value::<T>("unitarity", Some("depolarizing"), |ints, args, _| {
        let u = unitarity(ints[0], &common::cm(args)).unwrap();
        assert!(
            common::close(u, T::from_f64(0.25), slack::<T>(64.0)),
            "{}",
            u.to_f64()
        );
    });
    assert_eq!(count, 2);
}

#[test]
fn route_p_depolarizing_f64() {
    depolarizing_unitarity::<f64>();
}

#[test]
fn route_p_depolarizing_f32() {
    depolarizing_unitarity::<f32>();
}

/// `F_pro = sum R_pp / d^2` and `(d F + 1) / (d + 1)` is the average gate fidelity.
fn fidelity_relations<T: Float>() {
    for function in ["pauli_transfer_matrix", "unitarity"] {
        let count = each_value::<T>(function, None, |ints, args, _| {
            let n = ints[0];
            let (d, dim) = (1_usize << n, 4_usize.pow(u32::try_from(n).unwrap()));
            let j = common::cm(args);
            let r = ptm_of::<T>(n, args);
            let trace = (0..dim).fold(T::ZERO, |s, p| s + r[p * dim + p]);
            let f = process_fidelity(d, &j).unwrap();
            let want = trace / T::from_usize(d * d);
            assert!(
                common::close(f, want, 64.0),
                "{} {}",
                f.to_f64(),
                want.to_f64()
            );
            let avg = (T::from_usize(d) * f + T::ONE) / T::from_usize(d + 1);
            let got = average_gate_fidelity(d, &j).unwrap();
            assert!(common::close(avg, got, 64.0));
        });
        assert_eq!(count, 12);
    }
}

#[test]
fn route_p_fidelity_f64() {
    fidelity_relations::<f64>();
}

#[test]
fn route_p_fidelity_f32() {
    fidelity_relations::<f32>();
}

/// For one qubit the twirl is `p_P = (1 + sum_Q s_PQ l_Q) / 4` from the diagonal of `R`.
fn qubit_twirl_from_diagonal<T: Float>() {
    let count = each_value::<T>("pauli_transfer_matrix", None, |ints, args, _| {
        if ints[0] != 1 {
            return;
        }
        let r = ptm_of::<T>(1, args);
        let l = |k: usize| r[k * 4 + k];
        let (x, y, z) = (l(1), l(2), l(3));
        let four = T::from_usize(4);
        let want = [
            (T::ONE + x + y + z) / four,
            (T::ONE + x - y - z) / four,
            (T::ONE - x + y - z) / four,
            (T::ONE - x - y + z) / four,
        ];
        let mut p = [T::ZERO; 4];
        pauli_twirl(1, &common::cm(args), &mut p).unwrap();
        for (a, b) in p.iter().zip(want) {
            assert!(
                common::close(*a, b, slack::<T>(64.0)),
                "{} {}",
                a.to_f64(),
                b.to_f64()
            );
        }
    });
    assert_eq!(count, 12);
}

#[test]
fn route_p_qubit_twirl_f64() {
    qubit_twirl_from_diagonal::<f64>();
}

#[test]
fn route_p_qubit_twirl_f32() {
    qubit_twirl_from_diagonal::<f32>();
}

#[test]
fn out_too_short_names_out() {
    let j = [Complex::<f64>::zero(); 16];
    let mut short = [0.0_f64; 15];
    let got = pauli_transfer_matrix(1, &j, &mut short);
    assert!(
        matches!(got, Err(Error::InvalidInput { name: "out", .. })),
        "{got:?}"
    );
}
