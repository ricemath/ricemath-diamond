//! SVERIF checks: replay of the fresh points of `tests/sverif/generated/fresh_points.tsv` (made by
//! `tools/sverif/fresh_points.py`, route O in mpmath), and tests for statements of
//! `docs/sverif/dod.md` that had no test. Coverage limitations are recorded in the report.

#[cfg(test)]
mod common;

use common::{cm, flat, ints, num, nums, within, zeros};
use ricemath_diamond::bounds::{diamond_bounds, diamond_distance_bounds};
use ricemath_diamond::choi::{choi_from_kraus, choi_of_unitary, choi_output_trace};
use ricemath_diamond::discrim::*;
use ricemath_diamond::eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
use ricemath_diamond::norms::{
    helstrom_success, operator_norm, schatten_norm, state_fidelity, trace_norm,
};
use ricemath_diamond::pauli::*;
use ricemath_diamond::twirl::{
    average_gate_fidelity, pauli_transfer_matrix, pauli_twirl, process_fidelity, unitarity,
};
use ricemath_diamond::unitary::{unitary_diamond_from_phases, unitary_diamond_qubit};
use ricemath_diamond::witness::{diamond_lower_at, diamond_lower_product};
use ricemath_diamond::{Complex, Error, Float};

/// Calls `function` with the integers and float arguments of one fresh row.
fn call<T: Float>(function: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let m = |n: usize| &a[..n.min(a.len())];
    let z = |n: usize| zeros::<T>(n);
    match function {
        "hermitian_eigenvalues" => {
            let mut v = vec![T::ZERO; i[0]];
            hermitian_eigenvalues(i[0], &cm(a), &mut v).map(|()| v)
        }
        "hermitian_eigen" => {
            let (mut v, mut w) = (vec![T::ZERO; i[0]], z(i[0] * i[0]));
            hermitian_eigen(i[0], &cm(a), &mut v, &mut w).map(|()| v)
        }
        "psd_sqrt" => {
            let mut o = z(i[0] * i[0]);
            psd_sqrt(i[0], &cm(a), &mut o).map(|()| flat(&o))
        }
        "trace_norm" => trace_norm(i[0], &cm(a)).map(|v| vec![v]),
        "operator_norm" => operator_norm(i[0], &cm(a)).map(|v| vec![v]),
        "helstrom_success" => {
            let n = 2 * i[0] * i[0];
            helstrom_success(i[0], a[0], &cm(&a[1..=n]), &cm(&a[n + 1..])).map(|v| vec![v])
        }
        "choi_from_kraus" => {
            let n = i[0] * i[1];
            let mut o = z(n * n);
            choi_from_kraus(i[0], i[1], &cm(a), &mut o).map(|()| flat(&o))
        }
        "choi_of_unitary" => {
            let mut o = z(i[0].pow(4));
            choi_of_unitary(i[0], &cm(a), &mut o).map(|()| flat(&o))
        }
        "choi_output_trace" => {
            let mut o = z(i[0] * i[0]);
            choi_output_trace(i[0], i[1], &cm(a), &mut o).map(|()| flat(&o))
        }
        "diamond_bounds" => diamond_bounds(i[0], i[1], &cm(a)).map(|b| vec![b.lower, b.upper]),
        "diamond_distance_bounds" => {
            let n = 2 * (i[0] * i[1]).pow(2);
            diamond_distance_bounds(i[0], i[1], &cm(m(n)), &cm(&a[n..]))
                .map(|b| vec![b.lower, b.upper])
        }
        "diamond_lower_at" => {
            let n = 2 * (i[0] * i[1]).pow(2);
            diamond_lower_at(i[0], i[1], &cm(m(n)), &cm(&a[n..])).map(|v| vec![v])
        }
        "diamond_lower_product" => {
            let n = 2 * (i[0] * i[1]).pow(2);
            diamond_lower_product(i[0], i[1], &cm(m(n)), &cm(&a[n..])).map(|v| vec![v])
        }
        "pauli_diagonal_diamond" => pauli_diagonal_diamond(i[0], a).map(|v| vec![v]),
        "pauli_channel_diamond" => {
            pauli_channel_diamond(i[0], &a[..a.len() / 2], &a[a.len() / 2..]).map(|v| vec![v])
        }
        "qubit_ptm_diamond" => qubit_ptm_diamond(&a[..3], &a[3..]).map(|v| vec![v]),
        "depolarizing_diamond" => depolarizing_diamond(i[0], a[0], a[1]).map(|v| vec![v]),
        "unitary_diamond_from_phases" => unitary_diamond_from_phases(a).map(|v| vec![v]),
        "unitary_diamond_qubit" => {
            unitary_diamond_qubit(&cm(&a[..8]), &cm(&a[8..])).map(|v| vec![v])
        }
        "unitary_discrimination_from_phases" => {
            unitary_discrimination_from_phases(a[0], &a[1..]).map(|v| vec![v])
        }
        "unitary_discrimination_qubit" => {
            unitary_discrimination_qubit(a[0], &cm(&a[1..9]), &cm(&a[9..])).map(|v| vec![v])
        }
        "pauli_twirl" => {
            let mut o = vec![T::ZERO; 4usize.pow(u32::try_from(i[0]).unwrap())];
            pauli_twirl(i[0], &cm(a), &mut o).map(|()| o)
        }
        "average_gate_fidelity" => average_gate_fidelity(i[0], &cm(a)).map(|v| vec![v]),
        other => call_extra(other, i, a),
    }
}

fn call_extra<T: Float>(function: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let z = |n: usize| zeros::<T>(n);
    match function {
        "schatten_norm" => schatten_norm(i[0], &cm(&a[1..]), a[0]).map(|v| vec![v]),
        "state_fidelity" => {
            let n = 2 * i[0] * i[0];
            state_fidelity(i[0], &cm(&a[..n]), &cm(&a[n..])).map(|v| vec![v])
        }
        "unitary_diamond_copies_from_phases" => {
            unitary_diamond_copies_from_phases(a, u32::try_from(i[0]).unwrap()).map(|v| vec![v])
        }
        "unitary_discrimination_copies_from_phases" => {
            unitary_discrimination_copies_from_phases(a[0], &a[1..], u32::try_from(i[0]).unwrap())
                .map(|v| vec![v])
        }
        "copies_for_perfect_discrimination" => {
            copies_for_perfect_discrimination(a).map(|v| vec![T::from_u32(v)])
        }
        "pauli_channel_discrimination" => {
            let n = (a.len() - 1) / 2;
            pauli_channel_discrimination(a[0], i[0], &a[1..=n], &a[n + 1..]).map(|v| vec![v])
        }
        "depolarizing_discrimination" => {
            depolarizing_discrimination(a[0], i[0], a[1], a[2]).map(|v| vec![v])
        }
        "qubit_ptm_discrimination" => {
            qubit_ptm_discrimination(a[0], &a[1..4], &a[4..]).map(|v| vec![v])
        }
        "pauli_transfer_matrix" => {
            let mut o = vec![T::ZERO; 16usize.pow(u32::try_from(i[0]).unwrap())];
            pauli_transfer_matrix(i[0], &cm(a), &mut o).map(|()| o)
        }
        "process_fidelity" => process_fidelity(i[0], &cm(a)).map(|v| vec![v]),
        "unitarity" => unitarity(i[0], &cm(a)).map(|v| vec![v]),
        "weyl_channel_diamond" => {
            weyl_channel_diamond(i[0], &a[..a.len() / 2], &a[a.len() / 2..]).map(|v| vec![v])
        }
        "dephasing_diamond" => dephasing_diamond(i[0], a[0], a[1]).map(|v| vec![v]),
        "weyl_channel_choi" => {
            let mut o = z(i[0].pow(4));
            weyl_channel_choi(i[0], a, &mut o).map(|()| flat(&o))
        }
        other => panic!("no dispatch for {other}"),
    }
}

/// Route O (and X) of the fresh rows, with the route tolerance `k eps scale` of the fixtures.
fn fresh<T: Float>() -> usize {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    let head = lines.next().unwrap();
    assert!(
        head.starts_with("# generator: tools/sverif/fresh_points.py "),
        "{head}"
    );
    assert!(head.contains(" mpmath "), "{head}");
    let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let at = |n: &str| cols.iter().position(|c| *c == n).unwrap();
    let kcol = if T::MANTISSA_DIGITS == 53 {
        at("k64")
    } else {
        at("k32")
    };
    let mirror_col = if T::MANTISSA_DIGITS == 53 {
        at("mirror_error64")
    } else {
        at("mirror_error32")
    };
    assert!(head.contains("k=pow2(max(32,8*mirror_error)) per-row"));
    let (mut fails, mut rows) = (Vec::new(), 0);
    for line in lines {
        let r: Vec<&str> = line.split('\t').collect();
        let a: Vec<T> = nums(r[at("args")]).into_iter().map(T::from_f64).collect();
        let o = nums(r[at("o")]);
        let scale = num(r[at("scale")]);
        assert!(scale.is_finite() && scale >= 1.0);
        let unit = common::eps::<T>() * scale;
        let mirror_error = num(r[mirror_col]);
        assert!(mirror_error.is_finite() && mirror_error >= 0.0);
        let mut derived_k = 32_u32;
        while f64::from(derived_k) < 8.0 * mirror_error {
            derived_k = derived_k.checked_mul(2).unwrap();
        }
        assert_eq!(r[kcol].parse::<u32>().unwrap(), derived_k);
        let bound = num(r[kcol]) * unit;
        rows += 1;
        let name = format!(
            "{} {} ints={}",
            r[at("function")],
            r[at("case")],
            r[at("ints")]
        );
        let y: Vec<f64> = match call::<T>(r[at("function")], &ints(r[at("ints")]), &a) {
            Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
            Err(e) => {
                fails.push(format!("{name}: error {e:?}"));
                continue;
            }
        };
        let diff = |p: &[f64], q: &[f64]| {
            if p.len() != q.len() || p.iter().chain(q).any(|v| !v.is_finite()) {
                return f64::INFINITY;
            }
            p.iter()
                .zip(q)
                .fold(0.0_f64, |m, (u, v)| m.max((u - v).abs()))
        };
        let err = diff(&y, &o);
        if !within(err, bound) {
            fails.push(format!("{name}: route O error {err:e} bound {bound:e}"));
        }
        if r[at("x")] != "-" {
            let x = nums(r[at("x")]);
            if !within(diff(&y, &x), bound + diff(&x, &o)) {
                fails.push(format!("{name}: route X error {:e}", diff(&y, &x)));
            }
        }
    }
    common::finish("fresh_points.tsv", &fails);
    rows
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() >= 80);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 80);
}

fn c<T: Float>(re: f64, im: f64) -> Complex<T> {
    Complex::new(T::from_f64(re), T::from_f64(im))
}

fn name(e: Result<impl core::fmt::Debug, Error>) -> String {
    match e {
        Err(Error::InvalidInput { name, .. }) => name.to_string(),
        Err(Error::NoValue { .. }) => "NoValue".to_string(),
        Err(_) => "other".to_string(),
        Ok(v) => format!("Ok({v:?})"),
    }
}

/// D3.14: zero arc and a count beyond `u32::MAX` give `NoValue`, copies = 0 is rejected.
#[test]
fn copies_error_paths() {
    assert_eq!(
        name(copies_for_perfect_discrimination(&[0.5_f64, 0.5])),
        "NoValue"
    );
    assert_eq!(
        name(copies_for_perfect_discrimination(&[0.5_f64])),
        "NoValue"
    );
    assert_eq!(
        name(copies_for_perfect_discrimination(&[0.0_f64, 1e-12])),
        "NoValue"
    );
    assert!(matches!(
        unitary_diamond_copies_from_phases(&[0.0_f64, 1.0], 0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        unitary_discrimination_copies_from_phases(0.5_f64, &[0.0, 1.0], 0),
        Err(Error::InvalidInput { .. })
    ));
}

/// D3.15: the count is the least N with N a >= pi in the caller type (f32 and f64).
#[test]
fn copies_count_is_minimal() {
    fn check<T: Float>(arc: f64) {
        let a = T::from_f64(arc);
        let n = copies_for_perfect_discrimination(&[T::ZERO, a]).unwrap();
        let pi = T::from_f64(core::f64::consts::PI);
        assert!(T::from_u32(n) * a >= pi, "{arc}: {n} too small");
        assert!(
            n == 1 || T::from_u32(n - 1) * a < pi,
            "{arc}: {n} not minimal"
        );
    }
    for arc in [0.001, 0.3, 1.0, 3.1, 2.0_f64.powi(-20)] {
        check::<f64>(arc);
        check::<f32>(arc);
    }
}

/// D3.13: `schatten_norm` accepts p = 1 (equals the trace norm) and rejects p < 1 and non-finite p.
#[test]
fn schatten_p_range() {
    let a = [c(0.5, 0.0), c(0.25, 0.1), c(0.25, -0.1), c(-0.75, 0.0)];
    let t = trace_norm(2, &a).unwrap();
    assert!((schatten_norm(2, &a, 1.0_f64).unwrap() - t).abs() <= 64.0 * f64::EPSILON);
    for p in [0.999_f64, 0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name(schatten_norm(2, &a, p)), "p", "p={p}");
    }
    assert!(schatten_norm(2, &a, 1e6_f64).unwrap().is_finite());
}

/// D3.11: prior endpoints 0 and 1 are accepted, adjacent outside values and NaN rejected.
#[test]
fn prior_range() {
    let ph = [0.0_f64, 1.0];
    for w in [0.0, 1.0] {
        assert!(unitary_discrimination_from_phases(w, &ph).is_ok());
        assert!(helstrom_success(1, w, &[c(1.0, 0.0)], &[c(1.0, 0.0)]).is_ok());
    }
    for w in [
        -f64::MIN_POSITIVE,
        1.0 + f64::EPSILON,
        f64::NAN,
        f64::INFINITY,
    ] {
        assert_eq!(
            name(unitary_discrimination_from_phases(w, &ph)),
            "prior",
            "w={w}"
        );
    }
}

/// D3.4: `weyl_channel_choi` writes a prefix only.
#[test]
fn weyl_choi_leaves_the_tail() {
    let sentinel = Complex::new(f64::from_bits(0x7ff8_0000_dead_beef), 3.5);
    let mut out = vec![sentinel; 20];
    weyl_channel_choi(2, &[0.25, 0.25, 0.25, 0.25], &mut out).unwrap();
    for z in &out[16..] {
        assert!(z.re.to_bits() == sentinel.re.to_bits() && z.im.to_bits() == sentinel.im.to_bits());
    }
    let mut short = vec![sentinel; 15];
    assert_eq!(name(weyl_channel_choi(2, &[0.25; 4], &mut short)), "out");
}

/// D3.5: Hermitian acceptance (an upper entry off by 1 eps passes, off by 0.5 fails at the threshold).
#[test]
fn hermitian_threshold() {
    let mut a = [c::<f64>(1.0, 0.0), c(0.5, 0.25), c(0.5, -0.25), c(2.0, 0.0)];
    let mut v = [0.0; 2];
    assert!(hermitian_eigenvalues(2, &a, &mut v).is_ok());
    a[1] = c(0.5, 0.25 + 1e-3);
    assert_eq!(name(hermitian_eigenvalues(2, &a, &mut v)), "a");
    a[1] = c(0.5, 0.25 + 8.0 * f64::EPSILON);
    assert!(hermitian_eigenvalues(2, &a, &mut v).is_ok());
}

/// D3.7: `psd_sqrt` zeroes eigenvalues within c = 8 d eps max|lambda| and rejects those below -c.
#[test]
fn psd_cutoff() {
    let d = 2.0_f64;
    let cut = 8.0 * d * f64::EPSILON;
    let mk = |x: f64| [c::<f64>(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(x, 0.0)];
    let mut o = zeros::<f64>(4);
    assert!(psd_sqrt(2, &mk(-0.5 * cut), &mut o).is_ok());
    assert_eq!(o[3].re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(name(psd_sqrt(2, &mk(-2.0 * cut), &mut o)), "a");
}

/// D4.3 and D4.20-like identities: `depolarizing_diamond` equals the Pauli distance of the same weights.
#[test]
fn depolarizing_equals_pauli_distance() {
    let (p, q) = (0.25_f64, 0.5_f64);
    let d = depolarizing_diamond(2, p, q).unwrap();
    let w = |x: f64| [1.0 - x + x / 4.0, x / 4.0, x / 4.0, x / 4.0];
    let direct = pauli_channel_diamond(1, &w(p), &w(q)).unwrap();
    assert!((d - direct).abs() <= 64.0 * f64::EPSILON, "{d} {direct}");
    assert!(pauli_channel_diamond(1, &w(p), &w(p)).unwrap().abs() <= f64::EPSILON);
}

/// D4.11: unitary discrimination at w = 1/2 equals (1 + distance / 2) / 2.
#[test]
fn discrimination_half_prior() {
    let ph = [0.0_f64, 0.4, 1.1];
    let dist = unitary_diamond_from_phases(&ph).unwrap();
    let p = unitary_discrimination_from_phases(0.5, &ph).unwrap();
    assert!((p - (0.5 + dist / 4.0)).abs() <= 64.0 * f64::EPSILON);
}

/// D3.2: dimension endpoints and one beyond.
#[test]
fn dimension_endpoints() {
    let mut v = vec![0.0_f64; 17];
    assert!(hermitian_eigenvalues(0, &[], &mut v).is_err());
    assert_eq!(name(hermitian_eigenvalues(17, &[], &mut v)), "d");
    assert_eq!(name(trace_norm::<f64>(0, &[])), "d");
    assert_eq!(name(operator_norm::<f64>(usize::MAX, &[])), "d");
    assert_eq!(name(depolarizing_diamond(0, 0.5_f64, 0.5)), "d");
    assert_eq!(name(average_gate_fidelity::<f64>(usize::MAX, &[])), "d");
}

/// Rows of the fresh table: (function, ints, args) of each row.
fn fresh_rows() -> Vec<(String, String, Vec<f64>)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    lines.next().unwrap();
    let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let at = |n: &str| cols.iter().position(|c| *c == n).unwrap();
    lines
        .map(|l| {
            let r: Vec<&str> = l.split('\t').collect();
            (
                r[at("function")].to_string(),
                r[at("ints")].to_string(),
                nums(r[at("args")]),
            )
        })
        .collect()
}

#[test]
fn fresh_points_cover_b23_functions() {
    let rows = fresh_rows();
    let fixtures = common::Table::read_file("values.tsv");
    let cf = fixtures.col("function");
    for row in &fixtures.rows {
        assert!(
            rows.iter().any(|r| r.0 == row[cf]),
            "no fresh row of {}",
            row[cf]
        );
    }
}

fn arg_key(function: &str, ints: &str, a: &[f64], f32_rounding: bool) -> String {
    let bits: Vec<u64> = a
        .iter()
        .map(|x| {
            if f32_rounding {
                <f32 as Float>::from_f64(*x).to_f64().to_bits()
            } else {
                x.to_bits()
            }
        })
        .collect();
    format!("{function}|{ints}|{f32_rounding}|{bits:?}")
}

#[test]
fn fresh_inputs_do_not_repeat_fixtures_or_data() {
    let mut known: std::collections::HashSet<String> = std::collections::HashSet::default();
    let mut add = |f: &str, i: &str, a: Vec<f64>| {
        known.insert(arg_key(f, i, &a, false));
        known.insert(arg_key(f, i, &a, true));
    };
    for f in ["values.tsv", "values_f32.tsv"] {
        let t = common::Table::read_file(f);
        let (cf, ci, ca) = (t.col("function"), t.col("ints"), t.col("args"));
        for r in &t.rows {
            add(&r[cf], &r[ci], nums(&r[ca]));
        }
    }
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data")).unwrap() {
        let text = std::fs::read_to_string(f.unwrap().path()).unwrap();
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
        let at = |n: &str| cols.iter().position(|c| *c == n);
        if let (Some(cf), Some(ci), Some(ca)) = (at("function"), at("ints"), at("args")) {
            for l in lines {
                let r: Vec<&str> = l.split('\t').collect();
                add(r[cf], r[ci], nums(r[ca]));
            }
        }
    }
    for (f, i, a) in fresh_rows() {
        assert!(
            !known.contains(&arg_key(&f, &i, &a, false)),
            "{f} {i}: repeats f64"
        );
        assert!(
            !known.contains(&arg_key(&f, &i, &a, true)),
            "{f} {i}: repeats f32"
        );
    }
}

/// Max of |V diag(w) V^H - A| and |V^H V - I| for row-major `d x d` complex data (re, im pairs),
/// computed in f64 without the crate; column `k` of `v` belongs to `w[k]`.
fn reconstruction_residual(d: usize, a: &[f64], w: &[f64], v: &[f64]) -> f64 {
    let z = |m: &[f64], r: usize, c: usize| (m[2 * (r * d + c)], m[2 * (r * d + c) + 1]);
    let mut worst = 0.0_f64;
    for r in 0..d {
        for c in 0..d {
            let (mut sr, mut si, mut gr, mut gi) = (0.0, 0.0, 0.0, 0.0);
            for (k, wk) in w.iter().enumerate() {
                let (xr, xi) = z(v, r, k);
                let (yr, yi) = z(v, c, k);
                sr += wk * (xr * yr + xi * yi);
                si += wk * (xi * yr - xr * yi);
                let (pr, pi) = z(v, k, r);
                let (qr, qi) = z(v, k, c);
                gr += pr * qr + pi * qi;
                gi += pr * qi - pi * qr;
            }
            let (ar, ai) = z(a, r, c);
            let id = if r == c { 1.0 } else { 0.0 };
            for e in [sr - ar, si - ai, gr - id, gi] {
                if e.is_nan() {
                    return f64::INFINITY;
                }
                worst = worst.max(e.abs());
            }
        }
    }
    worst
}

fn eigenvectors_reconstruct<T: Float>() {
    let mut checked = 0;
    for (f, i, a) in fresh_rows()
        .into_iter()
        .filter(|r| r.0 == "hermitian_eigen")
    {
        let d = ints(&i)[0];
        let at: Vec<T> = a.iter().map(|x| T::from_f64(*x)).collect();
        let (mut w, mut v) = (vec![T::ZERO; d], zeros::<T>(d * d));
        hermitian_eigen(d, &cm(&at), &mut w, &mut v).unwrap();
        let w: Vec<f64> = w.iter().map(|x| x.to_f64()).collect();
        let v: Vec<f64> = flat(&v).iter().map(|x| x.to_f64()).collect();
        let a64: Vec<f64> = at.iter().map(|x| x.to_f64()).collect();
        let scale = a64.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
        let bound = 32.0 * common::eps::<T>() * f64::from(u32::try_from(d).unwrap()) * scale;
        let good = reconstruction_residual(d, &a64, &w, &v);
        assert!(
            within(good, bound),
            "{f} d={d}: residual {good:e} bound {bound:e}"
        );
        // Mutations judged by the same bound: a NaN entry and a scaled column.
        let mut nan = v.clone();
        nan[0] = f64::NAN;
        assert!(
            !within(reconstruction_residual(d, &a64, &w, &nan), bound),
            "NaN accepted"
        );
        let mut scaled = v.clone();
        for r in 0..d {
            scaled[2 * (r * d)] *= 1.01;
            scaled[2 * (r * d) + 1] *= 1.01;
        }
        assert!(
            !within(reconstruction_residual(d, &a64, &w, &scaled), bound),
            "scaling accepted"
        );
        // A wrong pairing of values and columns (reversed values) when the spectrum is not flat.
        if d >= 2 && (w[d - 1] - w[0]).abs() > 1e-3 {
            let rev: Vec<f64> = w.iter().rev().copied().collect();
            assert!(
                !within(reconstruction_residual(d, &a64, &rev, &v), bound),
                "pairing accepted"
            );
        }
        checked += 1;
    }
    assert!(checked >= 3);
}

#[test]
fn eigenvectors_reconstruct_f64() {
    eigenvectors_reconstruct::<f64>();
}

#[test]
fn eigenvectors_reconstruct_f32() {
    eigenvectors_reconstruct::<f32>();
}

/// Analytic constructions, not reference fixtures: identity channels and normalized scalars.
type Example = (&'static str, Vec<usize>, Vec<f64>, Vec<f64>);

fn example_cases() -> Vec<Example> {
    let mut cases = Vec::new();
    let one = vec![1.0, 0.0];
    let pair = [one.clone(), one.clone()].concat();
    let mut add = |f, i: &[usize], a: Vec<f64>, o: Vec<f64>| {
        cases.push((f, i.to_vec(), a, o));
    };
    for f in [
        "hermitian_eigenvalues",
        "hermitian_eigen",
        "trace_norm",
        "operator_norm",
    ] {
        add(f, &[1], one.clone(), vec![1.0]);
    }
    for f in ["psd_sqrt", "choi_of_unitary"] {
        add(f, &[1], one.clone(), one.clone());
    }
    for f in ["choi_from_kraus", "choi_output_trace"] {
        add(f, &[1, 1], one.clone(), one.clone());
    }
    add("diamond_bounds", &[1, 1], one.clone(), vec![1.0, 1.0]);
    add(
        "diamond_distance_bounds",
        &[1, 1],
        pair.clone(),
        vec![0.0, 0.0],
    );
    for f in ["diamond_lower_at", "diamond_lower_product"] {
        add(f, &[1, 1], pair.clone(), vec![1.0]);
    }
    add(
        "helstrom_success",
        &[1],
        [vec![0.5], pair.clone()].concat(),
        vec![0.5],
    );
    add("state_fidelity", &[1], pair, vec![1.0]);
    add(
        "schatten_norm",
        &[1],
        [vec![2.0], one.clone()].concat(),
        vec![1.0],
    );
    cases.extend(channel_examples());
    cases
}

fn channel_examples() -> Vec<Example> {
    let mut cases = Vec::new();
    let one = vec![1.0, 0.0];
    let mut add = |f, i: &[usize], a: Vec<f64>, o: Vec<f64>| {
        cases.push((f, i.to_vec(), a, o));
    };
    add(
        "pauli_diagonal_diamond",
        &[1],
        vec![1.0, 0.0, 0.0, 0.0],
        vec![1.0],
    );
    let weights = vec![0.25; 8];
    add("pauli_channel_diamond", &[1], weights.clone(), vec![0.0]);
    add(
        "pauli_channel_discrimination",
        &[1],
        [vec![0.5], weights].concat(),
        vec![0.5],
    );
    add("qubit_ptm_diamond", &[], vec![1.0; 6], vec![0.0]);
    add(
        "qubit_ptm_discrimination",
        &[],
        [vec![0.5], vec![1.0; 6]].concat(),
        vec![0.5],
    );
    for f in ["depolarizing_diamond", "dephasing_diamond"] {
        add(f, &[1], vec![0.0, 1.0], vec![0.0]);
    }
    add(
        "depolarizing_discrimination",
        &[1],
        vec![0.5, 0.0, 1.0],
        vec![0.5],
    );
    add("weyl_channel_diamond", &[1], vec![1.0, 1.0], vec![0.0]);
    add("weyl_channel_choi", &[1], vec![1.0], one.clone());
    for f in ["average_gate_fidelity", "process_fidelity"] {
        add(f, &[1], one.clone(), vec![1.0]);
    }
    cases.extend(unitary_examples());
    cases
}

fn unitary_examples() -> Vec<Example> {
    let mut cases = Vec::new();
    let mut add = |f, i: &[usize], a: Vec<f64>, o: Vec<f64>| {
        cases.push((f, i.to_vec(), a, o));
    };
    add("unitary_diamond_from_phases", &[], vec![0.0], vec![0.0]);
    add(
        "unitary_discrimination_from_phases",
        &[],
        vec![0.5, 0.0],
        vec![0.5],
    );
    let u = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let uu = [u.clone(), u].concat();
    add("unitary_diamond_qubit", &[], uu.clone(), vec![0.0]);
    add(
        "unitary_discrimination_qubit",
        &[],
        [vec![0.5], uu].concat(),
        vec![0.5],
    );
    add(
        "unitary_diamond_copies_from_phases",
        &[1],
        vec![0.0],
        vec![0.0],
    );
    add(
        "unitary_discrimination_copies_from_phases",
        &[1],
        vec![0.5, 0.0],
        vec![0.5],
    );
    add(
        "copies_for_perfect_discrimination",
        &[],
        vec![0.0, core::f64::consts::PI],
        vec![1.0],
    );
    let mut j = vec![0.0; 32];
    for k in 0..4 {
        j[2 * (4 * k + k)] = 0.5;
    }
    add("pauli_twirl", &[1], j.clone(), vec![0.25; 4]);
    let mut r = vec![0.0; 16];
    r[0] = 1.0;
    add("pauli_transfer_matrix", &[1], j.clone(), r);
    add("unitarity", &[1], j, vec![0.0]);
    cases
}

fn examples_and_nonfinite_edges<T: Float>() {
    let cases = example_cases();
    assert_eq!(cases.len(), 37);
    let unique: std::collections::HashSet<_> = cases.iter().map(|r| r.0).collect();
    assert_eq!(unique.len(), 37);
    for (f, i, a, expected) in cases {
        let mut a: Vec<T> = a.into_iter().map(T::from_f64).collect();
        let y = call(f, &i, &a).unwrap();
        assert_eq!(y.len(), expected.len(), "{f}: output length");
        for (v, o) in y.iter().zip(expected) {
            assert!(
                within((v.to_f64() - o).abs(), 32.0 * common::eps::<T>()),
                "{f}: {v} != {o}"
            );
        }
        // Probe every coordinate, including imaginary/upper entries, rather than one NaN per API.
        for k in 0..a.len() {
            let saved = a[k];
            for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
                a[k] = bad;
                assert!(
                    matches!(call(f, &i, &a), Err(Error::InvalidInput { .. })),
                    "{f}: coordinate {k} accepted {bad}"
                );
            }
            a[k] = saved;
        }
    }
}

#[test]
fn examples_and_nonfinite_edges_f32() {
    examples_and_nonfinite_edges::<f32>();
}

#[test]
fn examples_and_nonfinite_edges_f64() {
    examples_and_nonfinite_edges::<f64>();
}

fn structural_examples<T: Float>() {
    use ricemath_diamond::{DiamondBounds, MAX_DIM, VERSION};
    let (z, o, t, h) = (T::ZERO, T::ONE, T::TWO, T::HALF);
    let exact = |a: T, b: T| assert!(within((a - b).to_f64().abs(), 0.0));
    for (a, b) in [
        (T::from_f64(1.0), o),
        (T::from_u32(2), t),
        (T::from_usize(2), t),
        ((-o).abs(), o),
        (o.min(t), o),
        (o.max(t), t),
        (o.sqrt(), o),
        (z.hypot(o), o),
        (z.exp(), o),
        (o.ln(), z),
        (o.log2(), z),
        (o.powf(t), o),
        (z.sin(), z),
        (z.cos(), o),
        (h.floor(), z),
        (h.scale_pow2(1), o),
    ] {
        exact(a, b);
    }
    assert_eq!(o.exponent(), 1);
    assert!(T::NAN.is_nan() && !T::NAN.is_finite());
    assert!(!T::INFINITY.is_finite() && T::MAX.is_finite());
    assert!(T::MIN_POSITIVE > z && T::EPSILON > z);
    assert!(T::MANTISSA_DIGITS == 24 || T::MANTISSA_DIGITS == 53);
    exact(h + h, o);
    let a = Complex::new(o, z);
    let b = Complex::real(o);
    let zero = Complex::zero();
    let one = Complex::one();
    for v in [
        a,
        b,
        one,
        a.conj(),
        a.scale(o),
        a + zero,
        a - zero,
        a * one,
        -(-a),
    ] {
        exact(v.re, o);
        exact(v.im, z);
        assert!(v.is_finite());
    }
    exact(a.norm_sqr(), o);
    exact(a.abs(), o);
    let bounds = DiamondBounds { lower: z, upper: o };
    exact(bounds.lower, z);
    exact(bounds.upper, o);
    assert_eq!(MAX_DIM, 16);
    assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    let errors = [
        Error::InvalidInput {
            name: "a",
            reason: "example",
        },
        Error::NoValue { reason: "example" },
    ];
    for e in errors {
        let trait_object: &dyn core::error::Error = &e;
        assert!(trait_object.source().is_none());
        assert!(e.to_string().contains("example"));
        match e {
            Error::InvalidInput { name, reason } => {
                assert_eq!(name, "a");
                assert_eq!(reason, "example");
            }
            Error::NoValue { reason } => assert_eq!(reason, "example"),
            _ => panic!("unlisted error variant"),
        }
    }
}

#[test]
fn public_structural_examples() {
    structural_examples::<f32>();
    structural_examples::<f64>();
}

/// Inventory comes from declarations, not from the list of functions already replayed.
fn public_items() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut items = Vec::new();
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_str().unwrap();
        let source = std::fs::read_to_string(&path).unwrap();
        // Only the trait declares public Float members; implementations and tests do not.
        let declarations = if module == "float" {
            source.split("macro_rules!").next().unwrap()
        } else {
            &source
        };
        for line in declarations.lines() {
            // A pub trait inside a private module is not part of the public surface.
            if line.trim_start().starts_with("pub trait ") && !line.starts_with("pub trait ") {
                continue;
            }
            let line = line.trim();
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "))
                .or_else(|| line.strip_prefix("pub const "))
                .or_else(|| line.strip_prefix("pub enum "))
                .or_else(|| line.strip_prefix("pub struct "))
                .or_else(|| line.strip_prefix("pub trait "));
            let rest = rest.or_else(|| {
                if module == "float" {
                    line.strip_prefix("fn ")
                        .or_else(|| line.strip_prefix("const "))
                } else {
                    None
                }
            });
            if let Some(rest) = rest {
                let name = rest
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap();
                items.push(format!("{module}::{name}"));
            }
        }
    }
    items.extend([
        "error::InvalidInput".to_string(),
        "error::NoValue".to_string(),
    ]);
    items.sort();
    items.dedup();
    items
}

#[test]
fn public_inventory_has_checked_example_or_skipped_reason() {
    let Ok(report) = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif/report.md"),
    ) else {
        println!("docs/sverif absent from this package: skipped");
        return;
    };
    let report = report.as_str();
    let mut inventory = std::collections::HashMap::new();
    for line in report
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("::"))
    {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        let item = cols[1].trim_matches('`');
        assert!(
            inventory.insert(item, cols[2]).is_none(),
            "duplicate {item}"
        );
        assert!(cols.len() >= 6, "missing doc/edge assessment: {line}");
        for cell in &cols[2..5] {
            assert!(
                cell.starts_with("CHECKED: ") || cell.starts_with("SKIPPED: "),
                "{line}"
            );
            assert!(cell.len() > 20, "missing evidence/reason: {line}");
        }
    }
    let mut units = std::collections::HashMap::new();
    for line in report
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("::"))
    {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(
            cols[3].starts_with("CHECKED: "),
            "units/range/layout: {line}"
        );
        units.insert(cols[1].trim_matches('`').to_string(), cols[3].to_string());
    }
    let items = public_items();
    assert!(items.len() > 80);
    for item in &items {
        if units
            .get(item.as_str())
            .is_some_and(|c| c.contains("Units, range and layout line"))
        {
            assert!(
                item_docs(item).contains("Units, range and layout: "),
                "{item}: no units/range/layout rustdoc line"
            );
        }
    }
    assert_eq!(items.len(), inventory.len(), "stale inventory entry");
    for item in items {
        let example = inventory
            .get(item.as_str())
            .unwrap_or_else(|| panic!("no inventory of {item}"));
        if example.starts_with("CHECKED: rustdoc") {
            let (module, name) = item.split_once("::").unwrap();
            let src =
                std::fs::read_to_string(format!("{}/src/{module}.rs", env!("CARGO_MANIFEST_DIR")))
                    .unwrap();
            let before = src.split_once(&format!("\npub fn {name}<")).unwrap().0;
            let docs = before.trim_end().rsplit("\n\n").next().unwrap();
            for marker in ["# Usage", "# Errors", "# Examples", "# See also", "/// ```"] {
                assert!(docs.contains(marker), "{item}: missing {marker}");
            }
            assert!(
                example_cases().iter().any(|r| r.0 == name),
                "{item}: no executed example"
            );
        }
    }
}

/// The rustdoc and attribute lines directly above the declaration of `module::name`.
fn item_docs(item: &str) -> String {
    let (module, name) = item.split_once("::").unwrap();
    let src =
        std::fs::read_to_string(format!("{}/src/{module}.rs", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let src = if module == "float" {
        src.split("macro_rules!").next().unwrap().to_string()
    } else {
        src
    };
    let lines: Vec<&str> = src.lines().collect();
    let is_decl = |line: &str| {
        let t = line.trim();
        let rest = [
            "pub const fn ",
            "pub fn ",
            "pub const ",
            "pub enum ",
            "pub struct ",
            "pub trait ",
            "fn ",
            "const ",
            "",
        ]
        .iter()
        .find_map(|p| t.strip_prefix(p).filter(|r| r.starts_with(name)));
        rest.is_some_and(|r| {
            r[name.len()..]
                .chars()
                .next()
                .is_some_and(|c| !(c.is_alphanumeric() || c == '_'))
        }) && (t.starts_with("pub ")
            || module == "float"
            || (module == "error" && t.ends_with('{')))
    };
    let at = lines
        .iter()
        .position(|l| is_decl(l))
        .unwrap_or_else(|| panic!("no declaration of {item}"));
    let mut docs = Vec::new();
    for line in lines[..at].iter().rev() {
        let t = line.trim();
        if !(t.starts_with("///") || t.starts_with("#[")) {
            break;
        }
        docs.push(t.trim_start_matches('/').trim());
    }
    docs.reverse();
    docs.join(" ")
}

fn assert_error_field(field: &str, result: Result<impl core::fmt::Debug, Error>) {
    assert_eq!(name(result), field);
}

fn invalid_dimensions_and_parameters<T: Float>() {
    let (z, o, h) = (T::ZERO, T::ONE, T::HALF);
    macro_rules! bad {
        ($field:expr, $value:expr) => {
            assert_error_field($field, $value);
        };
    }
    for d in [0, ricemath_diamond::MAX_DIM + 1, usize::MAX] {
        bad!("d", hermitian_eigenvalues::<T>(d, &[], &mut []));
        bad!("d", hermitian_eigen::<T>(d, &[], &mut [], &mut []));
        bad!("d", psd_sqrt::<T>(d, &[], &mut []));
        bad!("d", trace_norm::<T>(d, &[]));
        bad!("d", operator_norm::<T>(d, &[]));
        bad!("d", schatten_norm(d, &[], o));
        bad!("d", state_fidelity::<T>(d, &[], &[]));
        bad!("d", helstrom_success(d, h, &[], &[]));
        bad!("d", choi_of_unitary::<T>(d, &[], &mut []));
        bad!("d_in", choi_from_kraus::<T>(d, 1, &[], &mut []));
        bad!("d_out", choi_from_kraus::<T>(1, d, &[], &mut []));
        bad!("d_in", choi_output_trace::<T>(d, 1, &[], &mut []));
        bad!("d_out", choi_output_trace::<T>(1, d, &[], &mut []));
        bad!("d_in", diamond_bounds::<T>(d, 1, &[]));
        bad!("d_out", diamond_bounds::<T>(1, d, &[]));
        bad!("d_in", diamond_distance_bounds::<T>(d, 1, &[], &[]));
        bad!("d_out", diamond_distance_bounds::<T>(1, d, &[], &[]));
        bad!("d_in", diamond_lower_at::<T>(d, 1, &[], &[]));
        bad!("d_out", diamond_lower_at::<T>(1, d, &[], &[]));
        bad!("d_in", diamond_lower_product::<T>(d, 1, &[], &[]));
        bad!("d_out", diamond_lower_product::<T>(1, d, &[], &[]));
        bad!("d", depolarizing_diamond(d, z, o));
        bad!("d", depolarizing_discrimination(h, d, z, o));
        bad!("d", weyl_channel_diamond::<T>(d, &[], &[]));
        bad!("d", dephasing_diamond(d, z, o));
    }
    for n in [0, 5, usize::MAX] {
        bad!("n", pauli_diagonal_diamond::<T>(n, &[]));
        bad!("n", pauli_channel_diamond::<T>(n, &[], &[]));
        bad!("n", pauli_channel_discrimination(h, n, &[], &[]));
    }
    for n in [0, 3, usize::MAX] {
        bad!("n", pauli_twirl::<T>(n, &[], &mut []));
        bad!("n", pauli_transfer_matrix::<T>(n, &[], &mut []));
        bad!("n", unitarity::<T>(n, &[]));
    }
    for d in [0, 5, usize::MAX] {
        bad!("d", average_gate_fidelity::<T>(d, &[]));
        bad!("d", process_fidelity::<T>(d, &[]));
        bad!("d", weyl_channel_choi::<T>(d, &[], &mut []));
    }
    invalid_parameters::<T>();
}

fn invalid_parameters<T: Float>() {
    let (z, o, h) = (T::ZERO, T::ONE, T::HALF);
    macro_rules! bad {
        ($field:expr, $value:expr) => {
            assert_error_field($field, $value);
        };
    }
    bad!("phases", unitary_diamond_from_phases::<T>(&[]));
    bad!("phases", unitary_discrimination_from_phases(h, &[]));
    bad!("phases", unitary_diamond_copies_from_phases::<T>(&[], 1));
    bad!(
        "phases",
        unitary_discrimination_copies_from_phases(h, &[], 1)
    );
    bad!("phases", copies_for_perfect_discrimination::<T>(&[]));
    bad!("u", unitary_diamond_qubit::<T>(&[], &[]));
    bad!("u", unitary_discrimination_qubit(h, &[], &[]));
    bad!("a", qubit_ptm_diamond::<T>(&[], &[]));
    bad!("a", qubit_ptm_discrimination(h, &[], &[]));
    for prior in [-T::EPSILON, o + T::EPSILON, T::NAN, T::INFINITY] {
        bad!("prior", unitary_discrimination_from_phases(prior, &[z]));
        bad!("prior", unitary_discrimination_qubit(prior, &[], &[]));
        bad!(
            "prior",
            unitary_discrimination_copies_from_phases(prior, &[z], 1)
        );
        bad!("prior", helstrom_success(1, prior, &[], &[]));
        bad!("prior", pauli_channel_discrimination(prior, 1, &[], &[]));
        bad!("prior", depolarizing_discrimination(prior, 1, z, o));
        bad!("prior", qubit_ptm_discrimination(prior, &[], &[]));
    }
    for (f, i, a, _) in example_cases().into_iter().filter(|r| {
        r.0.contains("discrimination") && r.0 != "copies_for_perfect_discrimination"
            || r.0 == "helstrom_success"
    }) {
        let mut a: Vec<T> = a.into_iter().map(T::from_f64).collect();
        for prior in [z, o] {
            a[0] = prior;
            let y = call(f, &i, &a).unwrap();
            assert!(
                within((y[0].to_f64() - 1.0).abs(), 32.0 * common::eps::<T>()),
                "{f}: endpoint"
            );
        }
    }
}

#[test]
fn invalid_dimensions_and_parameters_f32() {
    invalid_dimensions_and_parameters::<f32>();
}

#[test]
fn invalid_dimensions_and_parameters_f64() {
    invalid_dimensions_and_parameters::<f64>();
}

// ---- D3 probes (finding F1): one generic probe per statement D3.1 to D3.18, run in f32 and f64 ----

/// Makes one `#[test]` for f32 and one for f64 from a generic probe.
macro_rules! both {
    ($g:ident, $f32:ident, $f64:ident) => {
        #[test]
        fn $f32() {
            $g::<f32>();
        }
        #[test]
        fn $f64() {
            $g::<f64>();
        }
    };
}

fn tf<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

/// A diagonal matrix with the given caller-type diagonal.
fn diag_t<T: Float>(v: &[T]) -> Vec<Complex<T>> {
    let d = v.len();
    let mut a = zeros::<T>(d * d);
    for (i, x) in v.iter().enumerate() {
        a[i * d + i] = Complex::new(*x, T::ZERO);
    }
    a
}

fn diag<T: Float>(v: &[f64]) -> Vec<Complex<T>> {
    diag_t(&v.iter().map(|x| tf::<T>(*x)).collect::<Vec<_>>())
}

/// The error of `got` against `want` in units of the caller-type epsilon (relative unless want = 0).
fn rel<T: Float>(got: T, want: f64) -> f64 {
    let g = got.to_f64();
    let e = T::EPSILON.to_f64();
    if want == 0.0 {
        g.abs() / e
    } else {
        ((g - want) / want).abs() / e
    }
}

fn ident<T: Float>(d: usize) -> Vec<Complex<T>> {
    diag::<T>(&vec![1.0; d])
}

fn bits<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|x| x.to_f64().to_bits()).collect()
}

fn same<T: Float>(a: &[Complex<T>], s: Complex<T>) -> bool {
    a.iter().all(|z| {
        z.re.to_f64().to_bits() == s.re.to_f64().to_bits()
            && z.im.to_f64().to_bits() == s.im.to_f64().to_bits()
    })
}

/// D3.1: every float position rejects NaN and both infinities; zero, negative, subnormal and
/// largest finite values are accepted and obey the formula.
fn d3_01_float_positions<T: Float>() {
    let one = [T::ONE, T::HALF];
    let z = T::ZERO;
    for x in [T::NAN, T::INFINITY, -T::INFINITY] {
        for k in 0..4 {
            for im in [false, true] {
                let mut a = diag_t(&one);
                if im {
                    a[k].im = x;
                } else {
                    a[k].re = x;
                }
                assert_eq!(name(trace_norm(2, &a)), "a", "k={k} im={im} x={x}");
                assert_eq!(name(state_fidelity(2, &a, &diag::<T>(&[1.0, 0.0]))), "rho");
            }
        }
        assert_eq!(name(depolarizing_diamond(2, x, T::HALF)), "p");
        assert_eq!(name(depolarizing_diamond(2, T::HALF, x)), "q");
        assert_eq!(name(dephasing_diamond(2, T::HALF, x)), "q");
        assert_eq!(name(unitary_diamond_from_phases(&[z, x])), "phases");
        assert_eq!(name(schatten_norm(2, &diag_t(&one), x)), "p");
        assert_eq!(name(qubit_ptm_diamond(&[x, z, z], &[z; 3])), "a");
        assert_eq!(name(qubit_ptm_diamond(&[z; 3], &[z, z, x])), "b");
        assert_eq!(name(pauli_diagonal_diamond(1, &[z, x, z, z])), "c");
        assert_eq!(
            name(pauli_channel_diamond(1, &[x, z, z, z], &[T::ONE, z, z, z])),
            "p"
        );
        assert_eq!(
            name(unitary_discrimination_from_phases(x, &[z, T::ONE])),
            "prior"
        );
    }
    d3_01_finite::<T>();
}

/// D3.1, finite part: zero, negative, signed subnormal and largest finite values.
fn d3_01_finite<T: Float>() {
    let z = T::ZERO;
    let sub = T::MIN_POSITIVE * tf::<T>(0.25);
    assert!(sub > z && sub < T::MIN_POSITIVE);
    // Zero, negative, signed subnormal and largest finite diagonal entries.
    assert_eq!(
        trace_norm(2, &diag::<T>(&[0.0, 0.0])).unwrap().to_f64(),
        0.0
    );
    assert!(rel(trace_norm(2, &diag::<T>(&[-1.0, 0.5])).unwrap(), 1.5) <= 8.0);
    let s = trace_norm(2, &diag_t(&[sub, -sub])).unwrap();
    assert!(s > z && rel(s, 2.0 * sub.to_f64()) <= 8.0, "subnormal: {s}");
    let m = trace_norm(2, &diag_t(&[T::MAX, z])).unwrap();
    assert!(rel(m, T::MAX.to_f64()) <= 8.0, "max: {m}");
    let m = operator_norm(2, &diag_t(&[-T::MAX, z])).unwrap();
    assert!(rel(m, T::MAX.to_f64()) <= 8.0, "max: {m}");
    // Scalars: zero, negative, subnormal, largest finite.
    assert_eq!(depolarizing_diamond(2, z, z).unwrap().to_f64(), 0.0);
    for p in [-T::ONE, sub, -sub, T::MAX] {
        assert_eq!(
            depolarizing_diamond(2, p, p).unwrap().to_f64(),
            0.0,
            "p={p}"
        );
    }
    // Phases: a negative phase equals the shifted arc, a subnormal arc gives distance = arc.
    let neg = unitary_diamond_from_phases(&[-T::ONE, z]).unwrap();
    let pos = unitary_diamond_from_phases(&[z, T::ONE]).unwrap();
    assert!(rel(neg, pos.to_f64()) <= 4.0);
    let tiny = unitary_diamond_from_phases(&[z, sub]).unwrap();
    assert!(rel(tiny, sub.to_f64()) <= 8.0, "subnormal arc {tiny}");
    let big = unitary_diamond_from_phases(&[T::MAX, T::MAX]).unwrap();
    assert_eq!(big.to_f64(), 0.0);
}
both!(
    d3_01_float_positions,
    d3_01_float_positions_f32,
    d3_01_float_positions_f64
);

/// D3.2: dimension endpoints are accepted; 0, one beyond and `usize::MAX` are rejected without panic.
fn d3_02_dimension_endpoints<T: Float>() {
    let mut v = vec![T::ZERO; 17];
    for d in [1usize, 16] {
        assert!(hermitian_eigenvalues(d, &ident::<T>(d), &mut v).is_ok());
        assert!(
            rel(
                trace_norm(d, &ident::<T>(d)).unwrap(),
                f64::from(u32::try_from(d).unwrap())
            ) <= 64.0
        );
    }
    for d in [0usize, 17, usize::MAX] {
        assert_eq!(name(hermitian_eigenvalues::<T>(d, &[], &mut v)), "d");
        assert_eq!(name(trace_norm::<T>(d, &[])), "d");
        assert_eq!(name(state_fidelity::<T>(d, &[], &[])), "d");
    }
    for (di, dout) in [(1usize, 1usize), (1, 16), (16, 1), (4, 4)] {
        let big = di * dout;
        let mut out = zeros::<T>(big * big);
        assert!(choi_from_kraus(di, dout, &zeros::<T>(big), &mut out).is_ok());
        assert!(diamond_bounds(di, dout, &zeros::<T>(big * big)).is_ok());
    }
    for (di, dout, nm) in [
        (0usize, 1usize, "d_in"),
        (1, 0, "d_out"),
        (17, 1, "d_in"),
        (1, 17, "d_out"),
        (4, 5, "d_out"),
        (16, 16, "d_out"),
        (usize::MAX, usize::MAX, "d_in"),
    ] {
        assert_eq!(name(choi_from_kraus::<T>(di, dout, &[], &mut [])), nm);
        assert_eq!(name(diamond_lower_at::<T>(di, dout, &[], &[])), nm);
        assert!(diamond_bounds::<T>(di, dout, &[]).is_err());
    }
    d3_02_channels::<T>();
}

/// D3.2, channel part: unitary/Weyl d, Pauli n, twirl/PTM n and fidelity d endpoints.
fn d3_02_channels<T: Float>() {
    for d in [1usize, 4] {
        let mut out = zeros::<T>(d.pow(4));
        assert!(choi_of_unitary(d, &ident::<T>(d), &mut out).is_ok());
        let mut p = vec![T::ZERO; d * d];
        p[0] = T::ONE;
        assert!(weyl_channel_choi(d, &p, &mut out).is_ok());
    }
    for d in [0usize, 5, usize::MAX] {
        assert!(choi_of_unitary::<T>(d, &[], &mut []).is_err());
        assert_eq!(name(weyl_channel_choi::<T>(d, &[], &mut [])), "d");
    }
    for n in [1usize, 4] {
        let mut p = vec![T::ZERO; 4usize.pow(u32::try_from(n).unwrap())];
        p[0] = T::ONE;
        assert_eq!(pauli_channel_diamond(n, &p, &p).unwrap().to_f64(), 0.0);
    }
    for n in [0usize, 5, usize::MAX] {
        assert_eq!(name(pauli_channel_diamond::<T>(n, &[], &[])), "n");
    }
    for n in [1usize, 2] {
        let dim = 4usize.pow(u32::try_from(n).unwrap());
        let mut out = vec![T::ZERO; dim * dim];
        assert!(pauli_transfer_matrix(n, &zeros::<T>(dim * dim), &mut out).is_ok());
    }
    for n in [0usize, 3, usize::MAX] {
        assert_eq!(name(pauli_transfer_matrix::<T>(n, &[], &mut [])), "n");
        assert_eq!(name(pauli_twirl::<T>(n, &[], &mut [])), "n");
        assert_eq!(name(unitarity::<T>(n, &[])), "n");
    }
    for d in [0usize, 5, usize::MAX] {
        assert_eq!(name(average_gate_fidelity::<T>(d, &[])), "d");
        assert_eq!(name(process_fidelity::<T>(d, &[])), "d");
    }
}
both!(
    d3_02_dimension_endpoints,
    d3_02_dimension_endpoints_f32,
    d3_02_dimension_endpoints_f64
);

/// D3.3: inputs need the exact length; short outputs give the output argument error.
fn d3_03_slice_lengths<T: Float>() {
    let a = ident::<T>(2);
    let z = T::ZERO;
    for len in [0usize, 3, 5] {
        let x = vec![c::<T>(0.5, 0.0); len];
        assert_eq!(name(trace_norm(2, &x)), "a", "len {len}");
    }
    let mut vals = vec![z; 3];
    assert_eq!(name(hermitian_eigenvalues(2, &a, &mut vals[..1])), "values");
    assert!(hermitian_eigenvalues(2, &a, &mut vals[..2]).is_ok());
    assert!(hermitian_eigenvalues(2, &a, &mut vals[..3]).is_ok());
    let mut vecs = zeros::<T>(5);
    assert_eq!(
        name(hermitian_eigen(2, &a, &mut vals, &mut vecs[..3])),
        "vectors"
    );
    assert!(hermitian_eigen(2, &a, &mut vals, &mut vecs[..4]).is_ok());
    let mut out = zeros::<T>(5);
    assert_eq!(name(psd_sqrt(2, &a, &mut out[..3])), "out");
    assert!(psd_sqrt(2, &a, &mut out[..4]).is_ok());
    for (len, ok) in [(0usize, false), (1, true), (16, true), (17, false)] {
        let ph: Vec<T> = (0..len)
            .map(|k| tf::<T>(f64::from(u32::try_from(k).unwrap()) * 0.01))
            .collect();
        assert_eq!(unitary_diamond_from_phases(&ph).is_ok(), ok, "len {len}");
        if !ok {
            assert_eq!(name(unitary_diamond_from_phases(&ph)), "phases");
        }
    }
    d3_03_outputs::<T>();
}

/// D3.3, channel part: Kraus blocks, weights, Bloch vectors and output slices.
fn d3_03_outputs<T: Float>() {
    let z = T::ZERO;
    let mut j = zeros::<T>(17);
    for len in [0usize, 3, 5] {
        assert_eq!(
            name(choi_from_kraus(2, 2, &zeros::<T>(len), &mut j)),
            "kraus"
        );
    }
    assert!(choi_from_kraus(2, 2, &zeros::<T>(8), &mut j).is_ok());
    assert_eq!(
        name(choi_from_kraus(2, 2, &zeros::<T>(4), &mut j[..15])),
        "out"
    );
    for len in [3usize, 5] {
        assert_eq!(name(pauli_channel_diamond(1, &vec![z; len], &[z; 4])), "p");
        assert_eq!(name(pauli_channel_diamond(1, &[z; 4], &vec![z; len])), "q");
        assert_eq!(name(qubit_ptm_diamond(&vec![z; len - 1], &[z; 3])), "a");
    }
    assert_eq!(name(weyl_channel_choi(2, &[z; 4], &mut j[..15])), "out");
    assert_eq!(name(weyl_channel_choi(2, &[z; 3], &mut j)), "p");
    let mut o = zeros::<T>(4);
    assert_eq!(name(choi_output_trace(2, 2, &zeros::<T>(15), &mut o)), "j");
    assert_eq!(
        name(choi_output_trace(2, 2, &zeros::<T>(16), &mut o[..3])),
        "out"
    );
    let mut r = [z; 16];
    assert_eq!(name(pauli_twirl(1, &zeros::<T>(16), &mut r[..3])), "out");
    assert_eq!(
        name(pauli_transfer_matrix(1, &zeros::<T>(16), &mut r[..15])),
        "out"
    );
    assert_eq!(
        name(diamond_lower_product(2, 1, &zeros::<T>(4), &zeros::<T>(3))),
        "ket"
    );
}
both!(
    d3_03_slice_lengths,
    d3_03_slice_lengths_f32,
    d3_03_slice_lengths_f64
);

/// D3.4: every output API writes its prefix only; the tail keeps its bits.
fn d3_04_output_tails<T: Float>() {
    let s = c::<T>(-7.25, 3.5);
    let sr = tf::<T>(-7.25);
    let a = diag::<T>(&[1.0, 4.0]);
    let mut v = vec![sr; 5];
    hermitian_eigenvalues(2, &a, &mut v).unwrap();
    assert_eq!(bits(&v[2..]), bits(&[sr; 3]));
    let mut vecs = vec![s; 7];
    hermitian_eigen(2, &a, &mut v, &mut vecs).unwrap();
    assert!(same(&vecs[4..], s));
    let mut o = vec![s; 7];
    psd_sqrt(2, &a, &mut o).unwrap();
    assert!(same(&o[4..], s));
    let mut j = vec![s; 19];
    choi_from_kraus(2, 2, &ident::<T>(2), &mut j).unwrap();
    assert!(same(&j[16..], s));
    let mut j = vec![s; 19];
    choi_of_unitary(2, &ident::<T>(2), &mut j).unwrap();
    assert!(same(&j[16..], s));
    let mut t = vec![s; 7];
    choi_output_trace(2, 2, &j[..16], &mut t).unwrap();
    assert!(same(&t[4..], s));
    let mut w = vec![s; 19];
    weyl_channel_choi(2, &[tf::<T>(0.25); 4], &mut w).unwrap();
    assert!(same(&w[16..], s));
    let mut r = vec![sr; 7];
    pauli_twirl(1, &j[..16], &mut r).unwrap();
    assert_eq!(bits(&r[4..]), bits(&[sr; 3]));
    let mut r = vec![sr; 19];
    pauli_transfer_matrix(1, &j[..16], &mut r).unwrap();
    assert_eq!(bits(&r[16..]), bits(&[sr; 3]));
}
both!(
    d3_04_output_tails,
    d3_04_output_tails_f32,
    d3_04_output_tails_f64
);

/// D3.5: Hermitian acceptance changes at 64 eps m; accepted input uses the lower triangle and
/// the real diagonal.
fn d3_05_hermitian_threshold<T: Float>() {
    let base = vec![c::<T>(1.0, 0.0), c(0.5, 0.25), c(0.5, -0.25), c(2.0, 0.0)];
    let tol = tf::<T>(64.0) * T::EPSILON * T::TWO;
    let mut clean = [T::ZERO; 2];
    hermitian_eigenvalues(2, &base, &mut clean).unwrap();
    let mut v = [T::ZERO; 2];
    // Upper entry off by tol: accepted, same result. Off by 1.0625 tol: rejected.
    let mut a = base.clone();
    a[1].im = tf::<T>(0.25) + tol;
    hermitian_eigenvalues(2, &a, &mut v).unwrap();
    assert_eq!(bits(&v), bits(&clean));
    a[1].re = tf::<T>(0.5) - tol;
    hermitian_eigenvalues(2, &a, &mut v).unwrap();
    assert_eq!(bits(&v), bits(&clean));
    a[1].re = tf::<T>(0.5);
    a[1].im = tf::<T>(0.25) + tol * tf::<T>(1.0625);
    assert_eq!(name(hermitian_eigenvalues(2, &a, &mut v)), "a");
    // Diagonal imaginary part at tol (accepted, ignored) and 2 tol (rejected).
    let mut a = base.clone();
    a[3].im = tol;
    hermitian_eigenvalues(2, &a, &mut v).unwrap();
    assert_eq!(bits(&v), bits(&clean));
    a[3].im = tol * T::TWO;
    assert_eq!(name(hermitian_eigenvalues(2, &a, &mut v)), "a");
}
both!(
    d3_05_hermitian_threshold,
    d3_05_hermitian_threshold_f32,
    d3_05_hermitian_threshold_f64
);

/// D3.6: unitary, trace-one and unit-ket checks use the fixed 2^-12 tolerance.
fn d3_06_physical_tolerance<T: Float>() {
    let tol = tf::<T>(1.0 / 4096.0);
    let up = tol * (T::ONE + T::EPSILON);
    // [[1, t], [0, 1]]: U^dagger U - I has largest entry modulus t (and t^2).
    let shear = |t: T| {
        vec![
            Complex::new(T::ONE, T::ZERO),
            Complex::new(t, T::ZERO),
            Complex::zero(),
            Complex::new(T::ONE, T::ZERO),
        ]
    };
    let id = ident::<T>(2);
    let d = unitary_diamond_qubit(&shear(tol), &id).unwrap();
    assert!(d.is_finite() && d >= T::ZERO);
    assert_eq!(name(unitary_diamond_qubit(&shear(up), &id)), "u");
    assert_eq!(name(unitary_diamond_qubit(&id, &shear(up))), "v");
    assert!(unitary_discrimination_qubit(T::HALF, &id, &shear(tol)).is_ok());
    let mut j = zeros::<T>(16);
    assert!(choi_of_unitary(2, &shear(tol), &mut j).is_ok());
    assert_eq!(name(choi_of_unitary(2, &shear(up), &mut j)), "u");
    // A rotation rounded to f32 passes in T.
    let (cs, sn) = (f64::from(0.3_f32.cos()), f64::from(0.3_f32.sin()));
    let rot = vec![c::<T>(cs, 0.0), c(-sn, 0.0), c(sn, 0.0), c(cs, 0.0)];
    assert!(unitary_diamond_qubit(&rot, &id).is_ok());
    // Trace one: sigma of the witness and rho/sigma of the fidelity.
    let jw = diag::<T>(&[1.0, -1.0]);
    let sig = |x: T| diag_t(&[T::HALF + x, T::HALF]);
    assert!(diamond_lower_at(2, 1, &jw, &sig(tol)).is_ok());
    assert_eq!(
        name(diamond_lower_at(2, 1, &jw, &sig(tol * T::TWO))),
        "sigma"
    );
    assert!(state_fidelity(2, &sig(tol), &sig(T::ZERO)).is_ok());
    assert_eq!(
        name(state_fidelity(2, &sig(tol * T::TWO), &sig(T::ZERO))),
        "rho"
    );
    assert_eq!(
        name(state_fidelity(2, &sig(T::ZERO), &sig(tol * T::TWO))),
        "sigma"
    );
    // Unit ket: inside for both the norm and the squared norm, outside for both.
    let ket = |x: T| vec![Complex::new(T::ONE + x, T::ZERO), Complex::zero()];
    assert!(diamond_lower_product(2, 1, &jw, &ket(tol * tf::<T>(0.25))).is_ok());
    assert_eq!(
        name(diamond_lower_product(2, 1, &jw, &ket(tol * tf::<T>(3.0)))),
        "ket"
    );
}
both!(
    d3_06_physical_tolerance,
    d3_06_physical_tolerance_f32,
    d3_06_physical_tolerance_f64
);

/// D3.7: `psd_sqrt` and `diamond_lower_at` zero eigenvalues in [-c, c] and reject those below -c.
fn d3_07_psd_cutoff<T: Float>() {
    let cut = tf::<T>(16.0) * T::EPSILON;
    let mut o = zeros::<T>(4);
    for (x, zeroed) in [
        (-cut, true),
        (-cut * T::HALF, true),
        (T::ZERO, true),
        (cut, true),
        (cut * tf::<T>(4.0), false),
    ] {
        psd_sqrt(2, &diag_t(&[T::ONE, x]), &mut o).unwrap();
        if zeroed {
            assert_eq!(o[3].re.to_f64(), 0.0, "x={x}");
        } else {
            assert!(rel(o[3].re, x.to_f64().sqrt()) <= 8.0);
        }
    }
    assert_eq!(
        name(psd_sqrt(2, &diag_t(&[T::ONE, -cut * T::TWO]), &mut o)),
        "a"
    );
    let jw = diag::<T>(&[1.0, -1.0]);
    assert!(diamond_lower_at(2, 1, &jw, &diag_t(&[T::ONE, -cut * T::HALF])).is_ok());
    assert_eq!(
        name(diamond_lower_at(
            2,
            1,
            &jw,
            &diag_t(&[T::ONE, -cut * T::TWO])
        )),
        "sigma"
    );
}
both!(d3_07_psd_cutoff, d3_07_psd_cutoff_f32, d3_07_psd_cutoff_f64);

/// D3.8: `state_fidelity` trace and cutoff rules for rho and for the sandwich spectrum.
fn d3_08_fidelity_rules<T: Float>() {
    let cut = tf::<T>(16.0) * T::EPSILON;
    let pure = diag::<T>(&[1.0, 0.0]);
    assert!(rel(state_fidelity(2, &pure, &pure).unwrap(), 1.0) <= 8.0);
    assert_eq!(
        name(state_fidelity(2, &diag::<T>(&[1.5, -0.5]), &pure)),
        "rho"
    );
    assert!(state_fidelity(2, &diag_t(&[T::ONE, -cut * T::HALF]), &pure).is_ok());
    // A sigma with a negative eigenvalue is not rejected on its own: rho = |0><0| hides it.
    let neg = diag::<T>(&[1.5, -0.5]);
    assert!(rel(state_fidelity(2, &pure, &neg).unwrap(), 1.5) <= 8.0);
    // A negative sandwich eigenvalue beyond the cutoff is a sigma error.
    let mixed = diag::<T>(&[0.5, 0.5]);
    assert_eq!(name(state_fidelity(2, &mixed, &neg)), "sigma");
    // Inside the cutoff it is accepted.
    let small = diag_t(&[T::ONE, -cut * tf::<T>(0.25)]);
    assert!(state_fidelity(2, &mixed, &small).is_ok());
}
both!(
    d3_08_fidelity_rules,
    d3_08_fidelity_rules_f32,
    d3_08_fidelity_rules_f64
);

/// D3.9: zero, repeated, nearly repeated and power-of-two scaled spectra.
fn d3_09_eigen_spectra<T: Float>() {
    let k = if T::MANTISSA_DIGITS > 24 { 100 } else { 60 };
    let mut v = [T::ZERO; 2];
    let mut w = zeros::<T>(4);
    hermitian_eigen(2, &zeros::<T>(4), &mut v, &mut w).unwrap();
    assert_eq!(bits(&v), bits(&[T::ZERO; 2]));
    hermitian_eigen(2, &ident::<T>(2), &mut v, &mut w).unwrap();
    assert_eq!(bits(&v), bits(&[T::ONE; 2]));
    let near = diag_t(&[T::ONE + T::EPSILON, T::ONE]);
    hermitian_eigen(2, &near, &mut v, &mut w).unwrap();
    assert_eq!(bits(&v), bits(&[T::ONE, T::ONE + T::EPSILON]));
    for e in [k, -k] {
        let s = 2.0_f64.powi(e);
        let a = vec![c::<T>(2.0 * s, 0.0), c(s, 0.0), c(s, 0.0), c(2.0 * s, 0.0)];
        hermitian_eigen(2, &a, &mut v, &mut w).unwrap();
        assert!(
            rel(v[0], s) <= 64.0 && rel(v[1], 3.0 * s) <= 64.0,
            "2^{e}: {v:?}"
        );
        for r in 0..2 {
            let n = (0..2).fold(T::ZERO, |n, q| {
                let z = w[2 * r + q];
                n + z.re * z.re + z.im * z.im
            });
            assert!(rel(n, 1.0) <= 64.0, "row norm {n}");
        }
    }
}
both!(
    d3_09_eigen_spectra,
    d3_09_eigen_spectra_f32,
    d3_09_eigen_spectra_f64
);

/// The distance of the rounded phases against `2 sin(a / 2)` in f64 (2 for a >= pi).
fn arc_check<T: Float>(ph: &[f64], arc: fn(&[f64]) -> f64) {
    let t: Vec<T> = ph.iter().map(|x| tf::<T>(*x)).collect();
    let r: Vec<f64> = t.iter().map(|x| x.to_f64()).collect();
    let a = arc(&r);
    let want = if a >= core::f64::consts::PI {
        2.0
    } else {
        2.0 * (a / 2.0).sin()
    };
    let got = unitary_diamond_from_phases(&t).unwrap();
    assert!(rel(got, want) <= 64.0, "{ph:?}: {got} vs {want}");
}

/// D3.10: tiny arcs, wraparound, the pi switch and large phases, and the matrix form.
fn d3_10_phase_arcs<T: Float>() {
    let pi = core::f64::consts::PI;
    let tau = 2.0 * pi;
    let direct: fn(&[f64]) -> f64 = |r| r[1] - r[0];
    let wrap: fn(&[f64]) -> f64 = |r| 2.0 * core::f64::consts::PI - (r[1] - r[0]);
    arc_check::<T>(&[0.0, 2.0_f64.powi(-20)], direct);
    arc_check::<T>(&[0.0, 1e-4], direct);
    arc_check::<T>(&[0.0, pi - 1e-3], direct);
    arc_check::<T>(&[0.0, pi + 1e-3], wrap);
    arc_check::<T>(&[0.1, tau - 0.1], wrap);
    arc_check::<T>(&[1000.0, 1000.5], direct);
    arc_check::<T>(&[0.0, tau / 3.0, 2.0 * tau / 3.0], |_| 4.0);
    for th in [0.3, 1e-3] {
        let tt = tf::<T>(th);
        let v = vec![
            c::<T>(1.0, 0.0),
            Complex::zero(),
            Complex::zero(),
            Complex::new(tt.cos(), tt.sin()),
        ];
        let m = unitary_diamond_qubit(&ident::<T>(2), &v).unwrap();
        let p = unitary_diamond_from_phases(&[T::ZERO, tt]).unwrap();
        assert!(rel(m, p.to_f64()) <= 64.0, "theta {th}: {m} vs {p}");
    }
}
both!(d3_10_phase_arcs, d3_10_phase_arcs_f32, d3_10_phase_arcs_f64);

/// D3.11: every prior-taking function accepts 0 and 1 and reports a bad prior first.
fn d3_11_prior_endpoints<T: Float>() {
    let ph = [T::ZERO, T::ONE];
    let id = ident::<T>(2);
    let e0 = [T::ONE, T::ZERO, T::ZERO, T::ZERO];
    let one = [c::<T>(1.0, 0.0)];
    let l = [T::ONE; 3];
    for w in [T::ZERO, T::ONE] {
        for r in [
            unitary_discrimination_from_phases(w, &ph),
            unitary_discrimination_qubit(w, &id, &id),
            unitary_discrimination_copies_from_phases(w, &ph, 1),
            helstrom_success(1, w, &one, &one),
            pauli_channel_discrimination(w, 1, &e0, &e0),
            depolarizing_discrimination(w, 2, T::HALF, T::HALF),
            qubit_ptm_discrimination(w, &l, &l),
        ] {
            assert!(rel(r.unwrap(), 1.0) <= 8.0, "w={w}");
        }
    }
    for w in [
        -T::MIN_POSITIVE,
        T::ONE + T::EPSILON,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ] {
        for r in [
            unitary_discrimination_from_phases(w, &[]),
            unitary_discrimination_qubit(w, &[], &[]),
            unitary_discrimination_copies_from_phases(w, &[], 0),
            helstrom_success(1, w, &[], &[]),
            pauli_channel_discrimination(w, 0, &[], &[]),
            depolarizing_discrimination(w, 0, T::NAN, T::NAN),
            qubit_ptm_discrimination(w, &[], &[]),
        ] {
            assert_eq!(name(r), "prior", "w={w}");
        }
    }
}
both!(
    d3_11_prior_endpoints,
    d3_11_prior_endpoints_f32,
    d3_11_prior_endpoints_f64
);

/// D3.12: weight bounds without a sum check; unrestricted depolarizing/dephasing distance scalars.
fn d3_12_weights_and_scalars<T: Float>() {
    let z = T::ZERO;
    let one = T::ONE;
    assert!(
        pauli_channel_diamond(1, &[one, z, z, z], &[T::HALF, z, z, z])
            .unwrap()
            .is_finite()
    );
    assert!(
        pauli_channel_diamond(1, &[one; 4], &[z; 4])
            .unwrap()
            .is_finite()
    );
    assert!(
        weyl_channel_diamond(2, &[one; 4], &[z; 4])
            .unwrap()
            .is_finite()
    );
    for bad in [-T::MIN_POSITIVE, one + T::EPSILON] {
        assert_eq!(
            name(pauli_channel_diamond(1, &[bad, z, z, z], &[z; 4])),
            "p"
        );
        assert_eq!(
            name(pauli_channel_diamond(1, &[z; 4], &[z, z, z, bad])),
            "q"
        );
        assert_eq!(name(weyl_channel_diamond(2, &[bad, z, z, z], &[z; 4])), "p");
        assert_eq!(name(depolarizing_discrimination(T::HALF, 2, bad, z)), "p");
        assert_eq!(name(depolarizing_discrimination(T::HALF, 2, z, bad)), "q");
        assert_eq!(
            name(pauli_channel_discrimination(
                T::HALF,
                1,
                &[bad, z, z, z],
                &[z; 4]
            )),
            "p"
        );
    }
    let unit = depolarizing_diamond(2, tf::<T>(0.25), T::HALF).unwrap();
    let wide = depolarizing_diamond(2, T::TWO, -one).unwrap();
    assert!(
        rel(wide, 12.0 * unit.to_f64()) <= 64.0,
        "{wide} vs 12*{unit}"
    );
    let unit = dephasing_diamond(2, tf::<T>(0.25), T::HALF).unwrap();
    let wide = dephasing_diamond(2, -tf::<T>(3.0), tf::<T>(5.0)).unwrap();
    assert!(
        rel(wide, 32.0 * unit.to_f64()) <= 64.0,
        "{wide} vs 32*{unit}"
    );
}
both!(
    d3_12_weights_and_scalars,
    d3_12_weights_and_scalars_f32,
    d3_12_weights_and_scalars_f64
);

/// D3.13: `schatten_norm` accepts every finite p >= 1 and rejects p < 1 and nonfinite p.
fn d3_13_schatten_p<T: Float>() {
    let a = diag::<T>(&[2.0, -1.0]);
    assert!(rel(schatten_norm(2, &a, T::ONE).unwrap(), 3.0) <= 8.0);
    assert!(schatten_norm(2, &a, T::ONE + T::EPSILON).is_ok());
    let big = schatten_norm(2, &a, tf::<T>(1e6)).unwrap().to_f64();
    assert!((big - 2.0).abs() <= 1e-5, "p=1e6: {big}");
    assert!(rel(schatten_norm(2, &a, T::MAX).unwrap(), 2.0) <= 8.0);
    for p in [
        T::ONE - T::EPSILON,
        T::ZERO,
        -T::ONE,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ] {
        assert_eq!(name(schatten_norm(2, &a, p)), "p", "p={p}");
    }
    let k = if T::MANTISSA_DIGITS > 24 { 100 } else { 60 };
    for e in [k, -k] {
        let s = 2.0_f64.powi(e);
        let got = schatten_norm(2, &diag::<T>(&[s, s / 2.0]), tf::<T>(4.0)).unwrap();
        let want = s * (1.0_f64 + 1.0 / 16.0).powf(0.25);
        assert!(rel(got, want) <= 64.0, "2^{e}: {got} vs {want}");
    }
}
both!(d3_13_schatten_p, d3_13_schatten_p_f32, d3_13_schatten_p_f64);

/// D3.14: copies = 0 is rejected; zero arc and a count beyond `u32::MAX` give `NoValue`.
fn d3_14_copy_limits<T: Float>() {
    let (z, h) = (T::ZERO, T::HALF);
    assert_eq!(name(copies_for_perfect_discrimination(&[h])), "NoValue");
    assert_eq!(name(copies_for_perfect_discrimination(&[h, h])), "NoValue");
    assert_eq!(
        name(unitary_diamond_copies_from_phases(&[z, T::ONE], 0)),
        "copies"
    );
    assert_eq!(
        name(unitary_discrimination_copies_from_phases(
            h,
            &[z, T::ONE],
            0
        )),
        "copies"
    );
    let pi = tf::<T>(core::f64::consts::PI);
    let edge = core::f64::consts::PI / f64::from(u32::MAX);
    for f in [0.5, 0.99, 0.999_999, 1.000_001, 1.01, 2.0] {
        let a = tf::<T>(edge * f);
        let reachable = T::from_u32(u32::MAX) * a >= pi;
        let r = copies_for_perfect_discrimination(&[z, a]);
        if reachable {
            let n = r.unwrap();
            assert!(T::from_u32(n) * a >= pi);
        } else {
            assert_eq!(name(r), "NoValue", "f={f}");
        }
    }
    assert!(copies_for_perfect_discrimination(&[z, tf::<T>(edge * 2.0)]).is_ok());
    assert_eq!(
        name(copies_for_perfect_discrimination(&[z, tf::<T>(edge * 0.5)])),
        "NoValue"
    );
}
both!(
    d3_14_copy_limits,
    d3_14_copy_limits_f32,
    d3_14_copy_limits_f64
);

/// D3.15: the count is the least N with `from_u32(N) a >= pi` in `T`, also for f32 counts above 2^24.
fn d3_15_minimal_count<T: Float>() {
    let pi = tf::<T>(core::f64::consts::PI);
    let minimal = |a: T, what: &str| {
        let n = copies_for_perfect_discrimination(&[T::ZERO, a]).unwrap();
        assert!(T::from_u32(n) * a >= pi, "{what}: {n} too small");
        assert!(
            n == 1 || T::from_u32(n - 1) * a < pi,
            "{what}: {n} not minimal"
        );
    };
    for arc in [
        3.1,
        1.0,
        0.3,
        1e-3,
        2.0_f64.powi(-20),
        1e-7,
        1e-8,
        3e-9,
        1e-9,
    ] {
        minimal(tf::<T>(arc), &format!("arc {arc}"));
    }
    // Arcs pi / k: the product reaches pi exactly or by rounding near N = k.
    for k in [3u32, 7, 1000, 1 << 20, (1 << 24) + 1, 1 << 30] {
        minimal(pi / T::from_u32(k), &format!("pi/{k}"));
    }
}
both!(
    d3_15_minimal_count,
    d3_15_minimal_count_f32,
    d3_15_minimal_count_f64
);

/// D3.16: `d_in = 1` and `d_out = 1` bounds, and norms and bounds at 2^60 and 2^-60.
fn d3_16_bounds_extremes<T: Float>() {
    for e in [0, 60, -60] {
        let s = 2.0_f64.powi(e);
        let j = diag::<T>(&[s, -s / 2.0]);
        let b = diamond_bounds(1, 2, &j).unwrap();
        assert!(
            rel(b.lower, 1.5 * s) <= 64.0 && rel(b.upper, 1.5 * s) <= 64.0,
            "d_in=1 2^{e}: {b:?}"
        );
        let b = diamond_bounds(2, 1, &j).unwrap();
        assert!(
            rel(b.lower, 0.75 * s) <= 64.0 && rel(b.upper, s) <= 64.0,
            "d_out=1 2^{e}: {b:?}"
        );
        let b = diamond_distance_bounds(1, 2, &j, &zeros::<T>(4)).unwrap();
        assert!(rel(b.lower, 1.5 * s) <= 64.0, "distance 2^{e}: {b:?}");
        assert!(rel(trace_norm(2, &j).unwrap(), 1.5 * s) <= 64.0);
        assert!(rel(operator_norm(2, &j).unwrap(), s) <= 64.0);
    }
}
both!(
    d3_16_bounds_extremes,
    d3_16_bounds_extremes_f32,
    d3_16_bounds_extremes_f64
);

/// D3.17: each `InvalidInput` field is reachable from a public call, `NoValue` has a witness, and
/// the first bad argument in signature order is reported.
fn d3_17_error_fields<T: Float>() {
    let n = T::NAN;
    let z = T::ZERO;
    let bad2 = vec![c::<T>(f64::NAN, 0.0); 4];
    let id = ident::<T>(2);
    let jw = diag::<T>(&[1.0, -1.0]);
    let pure = diag::<T>(&[1.0, 0.0]);
    let mut o = zeros::<T>(16);
    let mut r = [z; 16];
    let table: Vec<(&str, String)> = vec![
        ("d", name(trace_norm::<T>(0, &[]))),
        ("a", name(trace_norm(2, &bad2))),
        ("d_in", name(diamond_lower_at::<T>(0, 0, &[], &[]))),
        ("d_out", name(diamond_lower_at::<T>(2, 0, &[], &[]))),
        ("j", name(diamond_lower_at(2, 1, &bad2, &bad2))),
        ("sigma", name(diamond_lower_at(2, 1, &jw, &bad2))),
        ("ket", name(diamond_lower_product(2, 1, &jw, &[]))),
        ("j1", name(diamond_distance_bounds(1, 2, &bad2, &bad2))),
        ("j2", name(diamond_distance_bounds(1, 2, &jw, &bad2))),
        ("rho", name(state_fidelity(2, &bad2, &bad2))),
        ("sigma", name(state_fidelity(2, &pure, &bad2))),
        ("rho", name(helstrom_success(2, T::HALF, &bad2, &bad2))),
        ("sigma", name(helstrom_success(2, T::HALF, &pure, &bad2))),
        ("values", name(hermitian_eigenvalues(2, &id, &mut r[..1]))),
        (
            "vectors",
            name(hermitian_eigen(2, &id, &mut r[..2], &mut o[..1])),
        ),
        ("out", name(psd_sqrt(2, &id, &mut o[..1]))),
        ("kraus", name(choi_from_kraus::<T>(2, 2, &[], &mut []))),
        ("u", name(unitary_diamond_qubit(&bad2, &bad2))),
        ("v", name(unitary_diamond_qubit(&id, &bad2))),
        ("phases", name(unitary_diamond_from_phases::<T>(&[]))),
        ("prior", name(unitary_discrimination_from_phases(n, &[]))),
        ("copies", name(unitary_diamond_copies_from_phases(&[z], 0))),
        ("n", name(pauli_channel_diamond::<T>(0, &[], &[]))),
        ("c", name(pauli_diagonal_diamond::<T>(1, &[]))),
        ("p", name(depolarizing_diamond(2, n, n))),
        ("q", name(depolarizing_diamond(2, z, n))),
        ("a", name(qubit_ptm_diamond::<T>(&[], &[]))),
        ("b", name(qubit_ptm_diamond(&[z; 3], &[]))),
        ("d", name(depolarizing_diamond(0, n, n))),
        ("d", name(average_gate_fidelity::<T>(0, &[]))),
        ("j", name(average_gate_fidelity(1, &bad2[..1]))),
        ("NoValue", name(copies_for_perfect_discrimination(&[z, z]))),
    ];
    for (want, got) in &table {
        assert_eq!(want, got);
    }
}
both!(
    d3_17_error_fields,
    d3_17_error_fields_f32,
    d3_17_error_fields_f64
);

/// D3.18: T results equal the f64 evaluation of the same (T-rounded) input when that value is
/// in range; beyond the range the result is never a NaN or a wrong finite value.
fn d3_18_range_against_f64<T: Float>() {
    for e in (-160..=160).step_by(20) {
        let s = 2.0_f64.powi(e);
        let want = trace_norm(2, &diag::<f64>(&[3.0 * s, -s])).unwrap();
        let at = diag::<T>(&[3.0 * s, -s]);
        let in_range =
            at[0].re.is_finite() && tf::<T>(want).is_finite() && tf::<T>(s) >= T::MIN_POSITIVE;
        match trace_norm(2, &at) {
            Ok(v) if in_range => assert!(rel(v, want) <= 64.0, "2^{e}: {v} vs {want}"),
            Ok(v) => assert!(
                !v.is_nan()
                    && (!v.is_finite()
                        || (v.to_f64() - want).abs() <= 0.5 * want + T::MIN_POSITIVE.to_f64()),
                "2^{e}: {v}"
            ),
            Err(_) => assert!(!in_range, "2^{e} rejected in range"),
        }
    }
    // Loss of distinguishability: the T result equals f64 on the T-rounded phases.
    for (p0, p1) in [(1000.0, 1000.0 + 1e-5), (0.0, 1e-30), (1.0, 1.0 + 1e-9)] {
        let t = [tf::<T>(p0), tf::<T>(p1)];
        let r = [t[0].to_f64(), t[1].to_f64()];
        let want = unitary_diamond_from_phases(&r).unwrap();
        let got = unitary_diamond_from_phases(&t).unwrap();
        let slack = 64.0 * T::EPSILON.to_f64() * r[0].abs().max(1.0);
        assert!(
            rel(got, want) <= 64.0 || (got.to_f64() - want).abs() <= slack,
            "{p0} {p1}: {got} vs {want}"
        );
    }
}
both!(
    d3_18_range_against_f64,
    d3_18_range_against_f64_f32,
    d3_18_range_against_f64_f64
);

// ---------------------------------------------------------------------------------------------
// D4 property sweep (finding F1, statements D4.1 to D4.21 of docs/sverif/dod.md). Inputs come
// from a seeded SplitMix64 generator in this file, never from tests/fixtures/ or tests/data/
// (`d4_inputs_are_not_fixture_inputs` checks that). Every input matrix and vector is built in
// f64 and rounded once to the caller type. Tolerance: `D4_K eps scale` with D4_K = 1024, a
// route P bound wider than the fixture factor k >= 32 of the oracle routes.
// ---------------------------------------------------------------------------------------------

type Z = (f64, f64);

const D4_K: f64 = 1024.0;
const TAU: f64 = 2.0 * core::f64::consts::PI;

fn fu(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn zm(a: Z, b: Z) -> Z {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn zc(a: Z) -> Z {
    (a.0, -a.1)
}

fn mm(n: usize, a: &[Z], b: &[Z]) -> Vec<Z> {
    let mut o = vec![(0.0, 0.0); n * n];
    for r in 0..n {
        for c in 0..n {
            let mut s = (0.0, 0.0);
            for k in 0..n {
                let p = zm(a[r * n + k], b[k * n + c]);
                s.0 += p.0;
                s.1 += p.1;
            }
            o[r * n + c] = s;
        }
    }
    o
}

fn adj(n: usize, a: &[Z]) -> Vec<Z> {
    let mut o = vec![(0.0, 0.0); n * n];
    for r in 0..n {
        for c in 0..n {
            o[c * n + r] = zc(a[r * n + c]);
        }
    }
    o
}

fn kron(n1: usize, a: &[Z], n2: usize, b: &[Z]) -> Vec<Z> {
    let n = n1 * n2;
    let mut o = vec![(0.0, 0.0); n * n];
    for r1 in 0..n1 {
        for c1 in 0..n1 {
            for r2 in 0..n2 {
                for c2 in 0..n2 {
                    o[(r1 * n2 + r2) * n + c1 * n2 + c2] = zm(a[r1 * n1 + c1], b[r2 * n2 + c2]);
                }
            }
        }
    }
    o
}

fn eye(n: usize) -> Vec<Z> {
    let mut o = vec![(0.0, 0.0); n * n];
    for i in 0..n {
        o[i * n + i] = (1.0, 0.0);
    }
    o
}

fn lin(a: &[Z], x: f64, b: &[Z], y: f64) -> Vec<Z> {
    a.iter()
        .zip(b)
        .map(|(p, q)| (x * p.0 + y * q.0, x * p.1 + y * q.1))
        .collect()
}

fn maxdiff(a: &[Z], b: &[Z]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0_f64, |m, (p, q)| {
        let e = (p.0 - q.0).hypot(p.1 - q.1);
        if e.is_nan() { f64::INFINITY } else { m.max(e) }
    })
}

fn maxabs(a: &[Z]) -> f64 {
    a.iter().fold(0.0_f64, |m, p| m.max(p.0.hypot(p.1)))
}

fn hermize(n: usize, a: &mut [Z]) {
    for r in 0..n {
        a[r * n + r].1 = 0.0;
        for c in r + 1..n {
            a[c * n + r] = zc(a[r * n + c]);
        }
    }
}

fn proj(n: usize, k: &[Z]) -> Vec<Z> {
    let mut o = vec![(0.0, 0.0); n * n];
    for r in 0..n {
        for c in 0..n {
            o[r * n + c] = zm(k[r], zc(k[c]));
        }
    }
    hermize(n, &mut o);
    o
}

fn trace_re(n: usize, a: &[Z]) -> f64 {
    (0..n).map(|i| a[i * n + i].0).sum()
}

fn tz<T: Float>(m: &[Z]) -> Vec<Complex<T>> {
    m.iter()
        .map(|p| Complex::new(T::from_f64(p.0), T::from_f64(p.1)))
        .collect()
}

fn fz<T: Float>(m: &[Complex<T>]) -> Vec<Z> {
    m.iter().map(|p| (p.re.to_f64(), p.im.to_f64())).collect()
}

fn tr<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|x| T::from_f64(*x)).collect()
}

fn fr<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

fn zflat(m: &[Z]) -> Vec<f64> {
    m.iter().flat_map(|p| [p.0, p.1]).collect()
}

std::thread_local! {
    /// Set while a sweep runs on f32-rounded common inputs (D4.21): normalization, unitarity and
    /// trace then hold only to f32 rounding, so the in-sweep checks use the f32 epsilon.
    static COMMON32: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

fn tol<T: Float>(scale: f64) -> f64 {
    let e = if COMMON32.with(core::cell::Cell::get) {
        common::eps::<f32>()
    } else {
        common::eps::<T>()
    };
    D4_K * e * scale.max(1.0)
}

fn near(what: &str, x: f64, y: f64, t: f64) {
    assert!(
        (x - y).abs() <= t,
        "{what}: {x:e} vs {y:e}, tolerance {t:e}"
    );
}

fn below(what: &str, x: f64, y: f64, t: f64) {
    assert!(x <= y + t, "{what}: {x:e} above {y:e}, tolerance {t:e}");
}

fn wrap(x: f64) -> f64 {
    x - TAU * (x / TAU).round()
}

/// Seeded input source: `SplitMix64`, inputs rounded to f32 first when `r32` (common inputs).
struct Sw {
    state: u64,
    r32: bool,
    log: Vec<Vec<f64>>,
    obs: Vec<f64>,
}

impl Sw {
    fn new(seed: u64, r32: bool) -> Self {
        Self {
            state: seed,
            r32,
            log: Vec::new(),
            obs: Vec::new(),
        }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn u(&mut self) -> f64 {
        f64::from_bits(0x3FF0_0000_0000_0000 | (self.next() >> 12)) - 1.0
    }

    fn sym(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }

    fn fin(&mut self, v: Vec<f64>) -> Vec<f64> {
        let v: Vec<f64> = if self.r32 {
            v.iter()
                .map(|x| <f32 as Float>::from_f64(*x).to_f64())
                .collect()
        } else {
            v
        };
        self.log.push(v.clone());
        v
    }

    fn finz(&mut self, m: &[Z]) -> Vec<Z> {
        let v = self.fin(zflat(m));
        v.chunks_exact(2).map(|p| (p[0], p[1])).collect()
    }

    fn scalar(&mut self, lo: f64, hi: f64) -> f64 {
        let x = lo + (hi - lo) * self.u();
        self.fin(vec![x])[0]
    }

    fn raw(&mut self, len: usize) -> Vec<Z> {
        (0..len).map(|_| (self.sym(), self.sym())).collect()
    }

    fn herm(&mut self, n: usize) -> Vec<Z> {
        let g = self.raw(n * n);
        let mut a = lin(&g, 0.5, &adj(n, &g), 0.5);
        hermize(n, &mut a);
        self.finz(&a)
    }

    /// `rows x cols` matrix with orthonormal columns (Gram-Schmidt of a random matrix).
    fn iso(&mut self, rows: usize, cols: usize) -> Vec<Z> {
        let mut m = self.raw(rows * cols);
        for c in 0..cols {
            for p in 0..c {
                let mut ip = (0.0, 0.0);
                for k in 0..rows {
                    let t = zm(zc(m[k * cols + p]), m[k * cols + c]);
                    ip.0 += t.0;
                    ip.1 += t.1;
                }
                for k in 0..rows {
                    let t = zm(ip, m[k * cols + p]);
                    m[k * cols + c].0 -= t.0;
                    m[k * cols + c].1 -= t.1;
                }
            }
            let norm = (0..rows)
                .map(|k| m[k * cols + c].0.powi(2) + m[k * cols + c].1.powi(2))
                .sum::<f64>()
                .sqrt();
            for k in 0..rows {
                m[k * cols + c].0 /= norm;
                m[k * cols + c].1 /= norm;
            }
        }
        m
    }

    fn unitary(&mut self, n: usize) -> Vec<Z> {
        let u = self.iso(n, n);
        self.finz(&u)
    }

    fn ket(&mut self, n: usize) -> Vec<Z> {
        let k = self.iso(n, 1);
        self.finz(&k)
    }

    /// Two orthogonal pure states.
    fn pure_pair(&mut self, n: usize) -> (Vec<Z>, Vec<Z>) {
        let m = self.iso(n, 2);
        let first: Vec<Z> = (0..n).map(|k| m[k * 2]).collect();
        let second: Vec<Z> = (0..n).map(|k| m[k * 2 + 1]).collect();
        (self.finz(&proj(n, &first)), self.finz(&proj(n, &second)))
    }

    /// Density matrix `G G^H / Tr` of rank at most `rank`.
    fn state(&mut self, n: usize, rank: usize) -> Vec<Z> {
        let g = self.raw(n * rank);
        let mut rho = vec![(0.0, 0.0); n * n];
        for r in 0..n {
            for c in 0..n {
                for k in 0..rank {
                    let t = zm(g[r * rank + k], zc(g[c * rank + k]));
                    rho[r * n + c].0 += t.0;
                    rho[r * n + c].1 += t.1;
                }
            }
        }
        let t = trace_re(n, &rho);
        let mut rho: Vec<Z> = rho.iter().map(|p| (p.0 / t, p.1 / t)).collect();
        hermize(n, &mut rho);
        self.finz(&rho)
    }

    fn probs(&mut self, k: usize) -> Vec<f64> {
        let v: Vec<f64> = (0..k).map(|_| self.u() + 0.01).collect();
        let s: f64 = v.iter().sum();
        self.fin(v.iter().map(|x| x / s).collect())
    }

    fn phases(&mut self, k: usize, a: f64) -> Vec<f64> {
        let v: Vec<f64> = (0..k).map(|_| a * self.sym()).collect();
        self.fin(v)
    }

    /// Kraus operators of a random trace-preserving map (rows of an isometry).
    fn channel(&mut self, d_in: usize, d_out: usize, m: usize) -> Vec<Z> {
        let v = self.iso(m * d_out, d_in);
        self.finz(&v)
    }
}

fn choi_k<T: Float>(d_in: usize, d_out: usize, k: &[Z]) -> Vec<Z> {
    let big = d_in * d_out;
    let mut out = zeros::<T>(big * big);
    choi_from_kraus(d_in, d_out, &tz::<T>(k), &mut out).unwrap();
    let mut j = fz(&out);
    hermize(big, &mut j);
    j
}

fn choi_u<T: Float>(d: usize, u: &[Z]) -> Vec<Z> {
    let mut out = zeros::<T>(d * d * d * d);
    choi_of_unitary(d, &tz::<T>(u), &mut out).unwrap();
    let mut j = fz(&out);
    hermize(d * d, &mut j);
    j
}

fn pauli1(k: usize) -> Vec<Z> {
    let (o, l, m) = ((0.0, 0.0), (1.0, 0.0), (-1.0, 0.0));
    match k {
        0 => vec![l, o, o, l],
        1 => vec![o, l, l, o],
        2 => vec![o, (0.0, -1.0), (0.0, 1.0), o],
        _ => vec![l, o, o, m],
    }
}

fn pauli_op(n: usize, m: usize) -> Vec<Z> {
    if n == 1 {
        pauli1(m)
    } else {
        kron(2, &pauli1(m / 4), 2, &pauli1(m % 4))
    }
}

/// +1 if the Pauli strings commute, -1 otherwise.
fn commute(n: usize, p: usize, q: usize) -> f64 {
    let (mut s, mut a, mut b) = (1.0, p, q);
    for _ in 0..n {
        let (x, y) = (a % 4, b % 4);
        if x != 0 && y != 0 && x != y {
            s = -s;
        }
        a /= 4;
        b /= 4;
    }
    s
}

fn pauli_kraus(n: usize, p: &[f64]) -> Vec<Z> {
    p.iter()
        .enumerate()
        .flat_map(|(m, w)| {
            let r = w.max(0.0).sqrt();
            pauli_op(n, m).into_iter().map(move |z| (r * z.0, r * z.1))
        })
        .collect()
}

/// Pauli transfer diagonal `(l_x, l_y, l_z)` of qubit Pauli probabilities.
fn lvec(p: &[f64]) -> Vec<f64> {
    vec![
        p[0] + p[1] - p[2] - p[3],
        p[0] - p[1] + p[2] - p[3],
        p[0] - p[1] - p[2] + p[3],
    ]
}

fn dep_weights(d2: usize, p: f64) -> Vec<f64> {
    let f = fu(d2);
    (0..d2)
        .map(|k| if k == 0 { 1.0 - p + p / f } else { p / f })
        .collect()
}

fn weyl_op(d: usize, x: usize, z: usize) -> Vec<Z> {
    let mut o = vec![(0.0, 0.0); d * d];
    for i in 0..d {
        let a = (i + x) % d;
        let angle = TAU * fu((z * i) % d) / fu(d);
        o[a * d + i] = (angle.cos(), angle.sin());
    }
    o
}

/// Eigenphases of a 2 x 2 unitary.
fn eigphases2(w: &[Z]) -> Vec<f64> {
    let t = (w[0].0 + w[3].0, w[0].1 + w[3].1);
    let det = zm(w[0], w[3]);
    let off = zm(w[1], w[2]);
    let det = (det.0 - off.0, det.1 - off.1);
    let t2 = zm(t, t);
    let disc = (t2.0 - 4.0 * det.0, t2.1 - 4.0 * det.1);
    let r = disc.0.hypot(disc.1);
    let s = (
        r.midpoint(disc.0).max(0.0).sqrt(),
        ((r - disc.0) / 2.0).max(0.0).sqrt().copysign(disc.1),
    );
    vec![(t.1 + s.1).atan2(t.0 + s.0), (t.1 - s.1).atan2(t.0 - s.0)]
}

fn d4_01<T: Float>(s: &mut Sw) {
    for d in [1, 2, 3, 5, 8] {
        let a = s.herm(d);
        let at = tz::<T>(&a);
        let (mut w, mut v) = (vec![T::ZERO; d], zeros::<T>(d * d));
        hermitian_eigen(d, &at, &mut w, &mut v).unwrap();
        let w = fr(&w);
        let t = tol::<T>(maxabs(&a) * fu(d));
        let residual = reconstruction_residual(d, &zflat(&a), &w, &zflat(&fz(&v)));
        below("D4.1 reconstruction and orthonormality", residual, 0.0, t);
        for k in 1..d {
            assert!(w[k - 1] <= w[k], "D4.1 ascending {w:?}");
        }
        near("D4.1 trace", w.iter().sum(), trace_re(d, &a), t);
        let mut only = vec![T::ZERO; d];
        hermitian_eigenvalues(d, &at, &mut only).unwrap();
        for (x, y) in fr(&only).iter().zip(&w) {
            near("D4.1 eigenvalues", *x, *y, t);
            s.obs.push(*y);
        }
        // A 1 x 1 state is always [1] (no fresh input); an f32-rounded rank-1 state can have an
        // eigenvalue below the f64 cutoff, which psd_sqrt rejects, so common inputs use full rank.
        let ranks: &[usize] = match (d, s.r32) {
            (1, _) => &[],
            (_, true) => &[d],
            _ => &[1, d],
        };
        for &rank in ranks {
            let rho = s.state(d, rank);
            let mut out = zeros::<T>(d * d);
            psd_sqrt(d, &tz::<T>(&rho), &mut out).unwrap();
            let root = fz(&out);
            below(
                "D4.1 root Hermitian",
                maxdiff(&root, &adj(d, &root)),
                0.0,
                t,
            );
            let sq = mm(d, &root, &root);
            below("D4.1 root squares", maxdiff(&sq, &rho), 0.0, t);
            s.obs.push(trace_re(d, &root));
        }
    }
}

fn d4_02<T: Float>(s: &mut Sw) {
    for i in 0..12 {
        let ph = s.phases(2 + i % 3, 2.0);
        let d = unitary_diamond_from_phases(&tr::<T>(&ph)).unwrap().to_f64();
        let t = tol::<T>(1.0);
        assert!((-t..=2.0 + t).contains(&d), "D4.2 range {d}");
        let rev: Vec<f64> = ph.iter().rev().copied().collect();
        let shift: Vec<f64> = ph.iter().map(|x| x + 0.375).collect();
        let neg: Vec<f64> = ph.iter().map(|x| -x).collect();
        for (what, q) in [("order", rev), ("common phase", shift), ("swap", neg)] {
            let e = unitary_diamond_from_phases(&tr::<T>(&q)).unwrap().to_f64();
            near(&format!("D4.2 {what}"), e, d, t);
        }
        s.obs.push(d);
        let (u, v) = (s.unitary(2), s.unitary(2));
        let q = unitary_diamond_qubit(&tz::<T>(&u), &tz::<T>(&v))
            .unwrap()
            .to_f64();
        // Rounded inputs are unitary only up to their defect; the forms may differ by it.
        let defect =
            maxdiff(&mm(2, &adj(2, &u), &u), &eye(2)) + maxdiff(&mm(2, &adj(2, &v), &v), &eye(2));
        let t = t + 64.0 * defect.sqrt() * defect.sqrt().max(f64::EPSILON);
        assert!((-t..=2.0 + t).contains(&q), "D4.2 qubit range {q}");
        let back = unitary_diamond_qubit(&tz::<T>(&v), &tz::<T>(&u))
            .unwrap()
            .to_f64();
        near("D4.2 qubit symmetric", back, q, t);
        let g = (0.7_f64.cos(), 0.7_f64.sin());
        let ug: Vec<Z> = u.iter().map(|z| zm(g, *z)).collect();
        let pg = unitary_diamond_qubit(&tz::<T>(&ug), &tz::<T>(&v))
            .unwrap()
            .to_f64();
        near("D4.2 qubit common phase", pg, q, t);
        let w = mm(2, &adj(2, &u), &v);
        let e = unitary_diamond_from_phases(&tr::<T>(&eigphases2(&w)))
            .unwrap()
            .to_f64();
        near("D4.2 qubit vs eigenphases", e, q, t);
        s.obs.push(q);
    }
}

fn d4_03<T: Float>(s: &mut Sw) {
    let t = tol::<T>(16.0);
    for n in [1, 2] {
        let k = if n == 1 { 4 } else { 16 };
        for _ in 0..4 {
            let (p, q) = (s.probs(k), s.probs(k));
            let (pt, qt) = (tr::<T>(&p), tr::<T>(&q));
            let d = pauli_channel_diamond(n, &pt, &qt).unwrap().to_f64();
            below(
                "D4.3 zero",
                pauli_channel_diamond(n, &pt, &pt).unwrap().to_f64(),
                0.0,
                t,
            );
            near(
                "D4.3 symmetric",
                pauli_channel_diamond(n, &qt, &pt).unwrap().to_f64(),
                d,
                t,
            );
            let c: Vec<f64> = p.iter().zip(&q).map(|(x, y)| x - y).collect();
            near(
                "D4.3 diagonal",
                pauli_diagonal_diamond(n, &tr::<T>(&c)).unwrap().to_f64(),
                d,
                t,
            );
            s.obs.push(d);
        }
    }
    for (d, n) in [(2, 1), (4, 2)] {
        let (p, q) = (s.scalar(0.0, 1.0), s.scalar(0.0, 1.0));
        let direct = depolarizing_diamond(d, T::from_f64(p), T::from_f64(q))
            .unwrap()
            .to_f64();
        let (wp, wq) = (dep_weights(d * d, p), dep_weights(d * d, q));
        let viaw = pauli_channel_diamond(n, &tr::<T>(&wp), &tr::<T>(&wq))
            .unwrap()
            .to_f64();
        near("D4.3 depolarizing weights", viaw, direct, t);
        if d == 2 {
            let (a, b) = ([1.0 - p; 3], [1.0 - q; 3]);
            let ptm = qubit_ptm_diamond(&tr::<T>(&a), &tr::<T>(&b))
                .unwrap()
                .to_f64();
            near("D4.3 depolarizing PTM", ptm, direct, t);
        }
        s.obs.push(direct);
    }
    for _ in 0..4 {
        let (p, q) = (s.probs(4), s.probs(4));
        let ptm = qubit_ptm_diamond(&tr::<T>(&lvec(&p)), &tr::<T>(&lvec(&q)))
            .unwrap()
            .to_f64();
        let pc = pauli_channel_diamond(1, &tr::<T>(&p), &tr::<T>(&q))
            .unwrap()
            .to_f64();
        near("D4.3 PTM vs Pauli", ptm, pc, t);
        s.obs.push(ptm);
    }
}

fn d4_04<T: Float>(s: &mut Sw) {
    for d in [1, 2, 3, 6, 10] {
        let a = s.herm(d);
        let scale = maxabs(&a) * fu(d);
        let t = tol::<T>(scale);
        let at = tz::<T>(&a);
        let tn = trace_norm(d, &at).unwrap().to_f64();
        let on = operator_norm(d, &at).unwrap().to_f64();
        assert!(tn >= 0.0 && on >= 0.0, "D4.4 nonnegative {tn} {on}");
        below("D4.4 operator <= trace", on, tn, t);
        for c in [-1.0, 2.0, -0.5, 0.375, 1024.0, 1.0 / 1024.0] {
            let ca: Vec<Z> = a.iter().map(|z| (c * z.0, c * z.1)).collect();
            let cat = tz::<T>(&ca);
            let tc = tol::<T>(scale * f64::abs(c));
            near(
                "D4.4 trace homogeneous",
                trace_norm(d, &cat).unwrap().to_f64(),
                f64::abs(c) * tn,
                tc,
            );
            near(
                "D4.4 operator homogeneous",
                operator_norm(d, &cat).unwrap().to_f64(),
                f64::abs(c) * on,
                tc,
            );
        }
        s.obs.push(tn);
        s.obs.push(on);
        if d >= 2 {
            let m = s.iso(d, 2);
            let first: Vec<Z> = (0..d).map(|k| m[k * 2]).collect();
            let second: Vec<Z> = (0..d).map(|k| m[k * 2 + 1]).collect();
            let delta = 0.01;
            let small = s.finz(&lin(&proj(d, &first), 1.0, &proj(d, &second), -delta));
            let st = tz::<T>(&small);
            let t = tol::<T>(fu(d));
            near(
                "D4.4 small negative kept",
                trace_norm(d, &st).unwrap().to_f64(),
                1.0 + delta,
                t,
            );
            near(
                "D4.4 small negative operator",
                operator_norm(d, &st).unwrap().to_f64(),
                1.0,
                t,
            );
        }
    }
}

fn d4_05<T: Float>(s: &mut Sw) {
    for d in [2, 3, 4] {
        let t = tol::<T>(fu(d));
        for i in 0..3 {
            let (rho, sigma) = (s.state(d, 1 + i % d), s.state(d, d));
            let (rt, st) = (tz::<T>(&rho), tz::<T>(&sigma));
            let w = s.scalar(0.0, 1.0);
            let wt = T::from_f64(w);
            let h = helstrom_success(d, wt, &rt, &st).unwrap().to_f64();
            let floor = w.max(1.0 - w);
            assert!(h >= floor - t && h <= 1.0 + t, "D4.5 range {h} prior {w}");
            let sw = helstrom_success(d, T::ONE - wt, &st, &rt).unwrap().to_f64();
            near("D4.5 swap", sw, h, t);
            near(
                "D4.5 equal",
                helstrom_success(d, wt, &rt, &rt).unwrap().to_f64(),
                floor,
                t,
            );
            for e in [T::ZERO, T::ONE] {
                near(
                    "D4.5 endpoint",
                    helstrom_success(d, e, &rt, &st).unwrap().to_f64(),
                    1.0,
                    t,
                );
            }
            let (a, b) = s.pure_pair(d);
            let o = helstrom_success(d, wt, &tz::<T>(&a), &tz::<T>(&b))
                .unwrap()
                .to_f64();
            near("D4.5 orthogonal", o, 1.0, t);
            s.obs.push(h);
        }
    }
}

fn d4_06<T: Float>(s: &mut Sw) {
    for (di, dout, m) in [(2, 2, 2), (2, 3, 1), (1, 4, 2), (4, 2, 2), (3, 3, 2)] {
        let big = di * dout;
        let t = tol::<T>(fu(big));
        let k = s.channel(di, dout, m);
        let mut out = zeros::<T>(big * big);
        choi_from_kraus(di, dout, &tz::<T>(&k), &mut out).unwrap();
        let raw = fz(&out);
        below("D4.6 Hermitian", maxdiff(&raw, &adj(big, &raw)), 0.0, t);
        let mut ev = vec![T::ZERO; big];
        hermitian_eigenvalues(big, &out, &mut ev).unwrap();
        let ev = fr(&ev);
        assert!(ev.iter().all(|x| *x >= -t), "D4.6 PSD {ev:?}");
        let mut tro = zeros::<T>(di * di);
        choi_output_trace(di, dout, &out, &mut tro).unwrap();
        below("D4.6 Tr_out J = I", maxdiff(&fz(&tro), &eye(di)), 0.0, t);
        s.obs.push(trace_re(big, &raw));
        s.obs.push(ev.iter().fold(0.0, |a, b| f64::max(a, *b)));
    }
    for d in [2, 3, 4] {
        let u = s.unitary(d);
        let a = choi_k::<T>(d, d, &u);
        let b = choi_u::<T>(d, &u);
        below(
            "D4.6 one Kraus = choi_of_unitary",
            maxdiff(&a, &b),
            0.0,
            tol::<T>(fu(d)),
        );
        s.obs.push(b[1].0);
    }
}

fn bounds_of<T: Float>(di: usize, dout: usize, a: &[Z], b: &[Z]) -> (f64, f64) {
    let r = diamond_distance_bounds(di, dout, &tz::<T>(a), &tz::<T>(b)).unwrap();
    (r.lower.to_f64(), r.upper.to_f64())
}

fn d4_07<T: Float>(s: &mut Sw) {
    let t = tol::<T>(16.0);
    for (di, dout) in [(2, 2), (2, 3)] {
        let (k1, k2) = (s.channel(di, dout, 2), s.channel(di, dout, 2));
        let (lo, up) = bounds_of::<T>(
            di,
            dout,
            &choi_k::<T>(di, dout, &k1),
            &choi_k::<T>(di, dout, &k2),
        );
        assert!(
            lo >= -t && lo <= up + t && up <= 2.0 + t,
            "D4.7 order {lo} {up}"
        );
        s.obs.push(lo);
        s.obs.push(up);
    }
    for _ in 0..3 {
        let (p, q) = (s.probs(4), s.probs(4));
        let (jp, jq) = (
            choi_k::<T>(2, 2, &pauli_kraus(1, &p)),
            choi_k::<T>(2, 2, &pauli_kraus(1, &q)),
        );
        let (lo, up) = bounds_of::<T>(2, 2, &jp, &jq);
        let exact = pauli_channel_diamond(1, &tr::<T>(&p), &tr::<T>(&q))
            .unwrap()
            .to_f64();
        near("D4.7 Pauli lower", lo, exact, t);
        near("D4.7 Pauli upper", up, exact, t);
        let (r1, r2) = (s.state(3, 3), s.state(3, 2));
        let (lo, up) = bounds_of::<T>(1, 3, &r1, &r2);
        let diff = trace_norm(3, &tz::<T>(&lin(&r1, 1.0, &r2, -1.0)))
            .unwrap()
            .to_f64();
        near("D4.7 d_in=1 lower", lo, diff, t);
        near("D4.7 d_in=1 upper", up, diff, t);
        let (u, v) = (s.unitary(2), s.unitary(2));
        let (lo, up) = bounds_of::<T>(2, 2, &choi_u::<T>(2, &u), &choi_u::<T>(2, &v));
        let exact = unitary_diamond_qubit(&tz::<T>(&u), &tz::<T>(&v))
            .unwrap()
            .to_f64();
        assert!(
            lo <= exact + t && exact <= up + t,
            "D4.7 unitary {lo} {exact} {up}"
        );
        s.obs.push(exact);
    }
}

fn d4_08<T: Float>(s: &mut Sw) {
    for (di, dout) in [(2, 2), (2, 3), (3, 2), (1, 5)] {
        let big = di * dout;
        let (j1, j2) = (s.herm(big), s.herm(big));
        let t = tol::<T>(fu(big) * maxabs(&j1).max(maxabs(&j2)));
        let (lo, up) = bounds_of::<T>(di, dout, &j1, &j2);
        let diff = lin(&j1, 1.0, &j2, -1.0);
        let r = diamond_bounds(di, dout, &tz::<T>(&diff)).unwrap();
        near("D4.8 lower = bounds of difference", lo, r.lower.to_f64(), t);
        near("D4.8 upper = bounds of difference", up, r.upper.to_f64(), t);
        let (sl, su) = bounds_of::<T>(di, dout, &j2, &j1);
        near("D4.8 symmetric lower", sl, lo, t);
        near("D4.8 symmetric upper", su, up, t);
        let (el, eu) = bounds_of::<T>(di, dout, &j1, &j1);
        below("D4.8 equal lower", el.abs(), 0.0, t);
        below("D4.8 equal upper", eu.abs(), 0.0, t);
        s.obs.push(lo);
        s.obs.push(up);
    }
}

fn d4_09<T: Float>(s: &mut Sw) {
    for (di, dout) in [(2, 2), (3, 2), (2, 3)] {
        let big = di * dout;
        let j = s.herm(big);
        let jt = tz::<T>(&j);
        let t = tol::<T>(fu(big) * maxabs(&j));
        let b = diamond_bounds(di, dout, &jt).unwrap();
        let mixed: Vec<Z> = eye(di).iter().map(|z| (z.0 / fu(di), 0.0)).collect();
        let at = diamond_lower_at(di, dout, &jt, &tz::<T>(&mixed))
            .unwrap()
            .to_f64();
        near("D4.9 lower_at(I/d_in) = lower", at, b.lower.to_f64(), t);
        let sigma = s.state(di, di);
        let ws = diamond_lower_at(di, dout, &jt, &tz::<T>(&sigma))
            .unwrap()
            .to_f64();
        let ket = s.ket(di);
        let wk = diamond_lower_product(di, dout, &jt, &tz::<T>(&ket))
            .unwrap()
            .to_f64();
        for w in [ws, wk] {
            assert!(w >= -t, "D4.9 nonnegative {w}");
            below("D4.9 witness <= upper", w, b.upper.to_f64(), t);
        }
        s.obs.push(ws);
        s.obs.push(wk);
    }
}

fn d4_10<T: Float>(s: &mut Sw) {
    for (di, dout) in [(2, 2), (3, 2), (2, 4), (4, 3)] {
        let big = di * dout;
        let j = s.herm(big);
        let jt = tz::<T>(&j);
        let psi = s.ket(di);
        let sigma = proj(di, &psi);
        let conj: Vec<Z> = psi.iter().map(|z| zc(*z)).collect();
        let a = diamond_lower_at(di, dout, &jt, &tz::<T>(&sigma))
            .unwrap()
            .to_f64();
        let b = diamond_lower_product(di, dout, &jt, &tz::<T>(&conj))
            .unwrap()
            .to_f64();
        near(
            "D4.10 pure sigma vs conj(psi)",
            a,
            b,
            tol::<T>(fu(big) * maxabs(&j)),
        );
        s.obs.push(a);
    }
}

fn d4_11<T: Float>(s: &mut Sw) {
    let t = tol::<T>(4.0);
    for i in 0..8 {
        let ph = s.phases(2 + i % 3, 2.0);
        let pt = tr::<T>(&ph);
        let w = s.scalar(0.0, 1.0);
        let dist = unitary_diamond_from_phases(&pt).unwrap().to_f64();
        let p = unitary_discrimination_from_phases(T::from_f64(w), &pt)
            .unwrap()
            .to_f64();
        assert!(p >= w.max(1.0 - w) - t && p <= 1.0 + t, "D4.11 range {p}");
        for e in [T::ZERO, T::ONE] {
            near(
                "D4.11 endpoint",
                unitary_discrimination_from_phases(e, &pt).unwrap().to_f64(),
                1.0,
                t,
            );
        }
        let half = unitary_discrimination_from_phases(T::from_f64(0.5), &pt)
            .unwrap()
            .to_f64();
        near("D4.11 half prior", half, 0.5 + dist / 4.0, t);
        let (u, v) = (tz::<T>(&s.unitary(2)), tz::<T>(&s.unitary(2)));
        let dq = unitary_diamond_qubit(&u, &v).unwrap().to_f64();
        let pq = unitary_discrimination_qubit(T::from_f64(w), &u, &v)
            .unwrap()
            .to_f64();
        assert!(
            pq >= w.max(1.0 - w) - t && pq <= 1.0 + t,
            "D4.11 qubit range {pq}"
        );
        let hq = unitary_discrimination_qubit(T::from_f64(0.5), &u, &v)
            .unwrap()
            .to_f64();
        near("D4.11 qubit half prior", hq, 0.5 + dq / 4.0, t);
        near(
            "D4.11 qubit endpoint",
            unitary_discrimination_qubit(T::ONE, &u, &v)
                .unwrap()
                .to_f64(),
            1.0,
            t,
        );
        near(
            "D4.11 equal",
            unitary_discrimination_qubit(T::from_f64(w), &u, &u)
                .unwrap()
                .to_f64(),
            w.max(1.0 - w),
            t,
        );
        s.obs.push(p);
        s.obs.push(pq);
    }
}

fn twirl_of<T: Float>(n: usize, j: &[Z]) -> Vec<f64> {
    let mut out = vec![T::ZERO; 1 << (2 * n)];
    pauli_twirl(n, &tz::<T>(j), &mut out).unwrap();
    fr(&out)
}

fn d4_12<T: Float>(s: &mut Sw) {
    for n in [1, 2] {
        let d = 1 << n;
        let t = tol::<T>(fu(d * d));
        for m in [1, 2, 3] {
            let k = s.channel(d, d, m);
            let w = twirl_of::<T>(n, &choi_k::<T>(d, d, &k));
            assert!(w.iter().all(|x| *x >= -t), "D4.12 nonnegative {w:?}");
            near("D4.12 sum", w.iter().sum(), 1.0, t);
            s.obs.extend(w);
        }
        let p = s.probs(d * d);
        let w = twirl_of::<T>(n, &choi_k::<T>(d, d, &pauli_kraus(n, &p)));
        for (x, y) in w.iter().zip(&p) {
            near("D4.12 Pauli recovery", *x, *y, t);
        }
    }
}

fn d4_13<T: Float>(s: &mut Sw) {
    for n in [1, 2] {
        let d = 1 << n;
        let t = tol::<T>(fu(d * d));
        let id = tz::<T>(&choi_u::<T>(d, &eye(d)));
        near(
            "D4.13 identity",
            average_gate_fidelity(d, &id).unwrap().to_f64(),
            1.0,
            t,
        );
        for m in [1, 2] {
            let j = choi_k::<T>(d, d, &s.channel(d, d, m));
            let pi = twirl_of::<T>(n, &j)[0];
            let f = average_gate_fidelity(d, &tz::<T>(&j)).unwrap().to_f64();
            near(
                "D4.13 (d p_I + 1)/(d + 1)",
                f,
                (fu(d) * pi + 1.0) / (fu(d) + 1.0),
                t,
            );
            assert!(f >= -t && f <= 1.0 + t, "D4.13 range {f}");
            s.obs.push(f);
        }
    }
}

fn d4_14<T: Float>(s: &mut Sw) {
    for d in [1, 2, 4, 9] {
        let a = s.herm(d);
        let at = tz::<T>(&a);
        let t = tol::<T>(fu(d) * maxabs(&a));
        let tn = trace_norm(d, &at).unwrap().to_f64();
        let on = operator_norm(d, &at).unwrap().to_f64();
        let frob = a.iter().map(|z| z.0 * z.0 + z.1 * z.1).sum::<f64>().sqrt();
        let sn = |p: f64| schatten_norm(d, &at, T::from_f64(p)).unwrap().to_f64();
        near("D4.14 p=1 trace norm", sn(1.0), tn, t);
        near("D4.14 p=2 Frobenius", sn(2.0), frob, t);
        let mut last = f64::INFINITY;
        for p in [1.0, 1.25, 2.0, 3.0, 7.5, 40.0] {
            let v = sn(p);
            below("D4.14 decreasing", v, last, t);
            below("D4.14 bounds operator norm", on, v, t);
            last = v;
            s.obs.push(v);
        }
    }
}

fn d4_15<T: Float>(s: &mut Sw) {
    for d in [2, 3, 4] {
        let tf = tol::<T>(fu(d)) + 16.0 * common::eps::<T>().sqrt();
        // f32-rounded rank-deficient states can have an eigenvalue below the f64 cutoff (rejected
        // as negative), so the common-input run of D4.21 uses full-rank states only.
        let ranks = if s.r32 { vec![d] } else { vec![1, d - 1, d] };
        for rank in ranks {
            let (rho, sigma) = (s.state(d, rank), s.state(d, d));
            let (rt, st) = (tz::<T>(&rho), tz::<T>(&sigma));
            let f = state_fidelity(d, &rt, &st).unwrap().to_f64();
            near(
                "D4.15 symmetric",
                state_fidelity(d, &st, &rt).unwrap().to_f64(),
                f,
                tf,
            );
            // state_fidelity requires Tr rho = 1 (InvalidInput otherwise), so (Tr rho)^2 = Tr(rho)^2 of the input.
            let tr2 = trace_re(d, &rho) * trace_re(d, &rho);
            near(
                "D4.15 equal (Tr rho)^2",
                state_fidelity(d, &rt, &rt).unwrap().to_f64(),
                tr2,
                tf,
            );
            if rank == 1 {
                let overlap = trace_re(d, &mm(d, &rho, &sigma));
                near("D4.15 pure Tr(rho sigma)", f, overlap, tf);
            }
            let dist = trace_norm(d, &tz::<T>(&lin(&rho, 1.0, &sigma, -1.0)))
                .unwrap()
                .to_f64()
                / 2.0;
            below("D4.15 1 - sqrt F <= D", 1.0 - f.max(0.0).sqrt(), dist, tf);
            below(
                "D4.15 D <= sqrt(1 - F)",
                dist,
                (1.0 - f).max(0.0).sqrt(),
                tf.sqrt(),
            );
            s.obs.push(f);
        }
    }
}

fn ptm_of<T: Float>(n: usize, j: &[Z]) -> Vec<f64> {
    let mut out = vec![T::ZERO; 1 << (4 * n)];
    pauli_transfer_matrix(n, &tz::<T>(j), &mut out).unwrap();
    fr(&out)
}

fn unitarity_of<T: Float>(n: usize, j: &[Z]) -> f64 {
    unitarity(n, &tz::<T>(j)).unwrap().to_f64()
}

fn d4_16<T: Float>(s: &mut Sw) {
    for n in [1, 2] {
        let d = 1 << n;
        let q = d * d;
        let t = tol::<T>(fu(q * q));
        let jid = choi_u::<T>(d, &eye(d));
        let r = ptm_of::<T>(n, &jid);
        let id: Vec<Z> = eye(q);
        let rz: Vec<Z> = r.iter().map(|x| (*x, 0.0)).collect();
        below("D4.16 identity PTM", maxdiff(&rz, &id), 0.0, t);
        let u = s.unitary(d);
        let ju = choi_u::<T>(d, &u);
        let ru: Vec<Z> = ptm_of::<T>(n, &ju).iter().map(|x| (*x, 0.0)).collect();
        below(
            "D4.16 R R^T = I",
            maxdiff(&mm(q, &ru, &adj(q, &ru)), &id),
            0.0,
            t,
        );
        near("D4.16 unitary unitarity", unitarity_of::<T>(n, &ju), 1.0, t);
        let p = s.scalar(0.0, 1.0);
        let full: Vec<Z> = eye(q).iter().map(|z| (z.0 / fu(d), 0.0)).collect();
        let jd = lin(&jid, 1.0 - p, &full, p);
        near(
            "D4.16 depolarizing unitarity",
            unitarity_of::<T>(n, &jd),
            (1.0 - p) * (1.0 - p),
            t,
        );
        s.obs.push(unitarity_of::<T>(n, &ju));
    }
    let t = tol::<T>(16.0);
    let g = s.scalar(0.05, 0.95);
    let k = vec![
        (1.0, 0.0),
        (0.0, 0.0),
        (0.0, 0.0),
        ((1.0 - g).sqrt(), 0.0),
        (0.0, 0.0),
        (g.sqrt(), 0.0),
        (0.0, 0.0),
        (0.0, 0.0),
    ];
    let j = choi_k::<T>(2, 2, &k);
    let r = ptm_of::<T>(1, &j);
    near("D4.16 nonunital column", r[12], g, t);
    near("D4.16 R_00", r[0], 1.0, t);
    let un = (2.0 * (1.0 - g) + (1.0 - g) * (1.0 - g)) / 3.0;
    near("D4.16 nonunital unitarity", unitarity_of::<T>(1, &j), un, t);
    s.obs.push(r[12]);
}

fn d4_17<T: Float>(s: &mut Sw) {
    for (n, m) in [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2)] {
        let d = 1 << n;
        let q = d * d;
        let t = tol::<T>(fu(q * q));
        let j = choi_k::<T>(d, d, &s.channel(d, d, m));
        let r = ptm_of::<T>(n, &j);
        let diag: f64 = (0..q).map(|p| r[p * q + p]).sum();
        let fp = process_fidelity(d, &tz::<T>(&j)).unwrap().to_f64();
        near("D4.17 process = sum R_pp / d^2", fp, diag / fu(q), t);
        let fa = average_gate_fidelity(d, &tz::<T>(&j)).unwrap().to_f64();
        near(
            "D4.17 average = (dF+1)/(d+1)",
            fa,
            (fu(d) * fp + 1.0) / (fu(d) + 1.0),
            t,
        );
        let w = twirl_of::<T>(n, &j);
        for qq in 0..q {
            let x: f64 = w
                .iter()
                .enumerate()
                .map(|(p, v)| v * commute(n, p, qq))
                .sum();
            near("D4.17 twirl vs PTM diagonal", x, r[qq * q + qq], t);
        }
        s.obs.push(fp);
    }
}

fn d4_18<T: Float>(s: &mut Sw) {
    let t = tol::<T>(64.0);
    let (p, q) = (s.probs(4), s.probs(4));
    let perm = |w: &[f64]| vec![w[0], w[2], w[3], w[1]];
    let wd = weyl_channel_diamond(2, &tr::<T>(&p), &tr::<T>(&q))
        .unwrap()
        .to_f64();
    let pd = pauli_channel_diamond(1, &tr::<T>(&perm(&p)), &tr::<T>(&perm(&q)))
        .unwrap()
        .to_f64();
    near("D4.18 Weyl = Pauli at d=2", wd, pd, t);
    s.obs.push(wd);
    for d in [2, 3, 5, 7] {
        let (a, b) = (s.scalar(0.0, 1.0), s.scalar(0.0, 1.0));
        let (pa, pb) = (dep_weights(d * d, a), dep_weights(d * d, b));
        let w = weyl_channel_diamond(d, &tr::<T>(&pa), &tr::<T>(&pb))
            .unwrap()
            .to_f64();
        near(
            "D4.18 depolarizing",
            w,
            depolarizing_diamond(d, T::from_f64(a), T::from_f64(b))
                .unwrap()
                .to_f64(),
            t,
        );
        let deph = |x: f64| -> Vec<f64> {
            (0..d * d)
                .map(|k| match k {
                    0 => 1.0 - x + x / fu(d),
                    k if k < d => x / fu(d),
                    _ => 0.0,
                })
                .collect()
        };
        let w = weyl_channel_diamond(d, &tr::<T>(&deph(a)), &tr::<T>(&deph(b)))
            .unwrap()
            .to_f64();
        near(
            "D4.18 dephasing",
            w,
            dephasing_diamond(d, T::from_f64(a), T::from_f64(b))
                .unwrap()
                .to_f64(),
            t,
        );
        s.obs.push(w);
    }
    d4_18_choi::<T>(s, t);
}

/// D4.18, second part: Weyl Choi bounds meet, trace preservation and the Kraus construction.
fn d4_18_choi<T: Float>(s: &mut Sw, t: f64) {
    for d in [2, 3, 4] {
        let q = d * d;
        let (p, r) = (s.probs(q), s.probs(q));
        let choi = |w: &[f64]| {
            let mut out = zeros::<T>(q * q);
            weyl_channel_choi(d, &tr::<T>(w), &mut out).unwrap();
            fz(&out)
        };
        let (jp, jr) = (choi(&p), choi(&r));
        let exact = weyl_channel_diamond(d, &tr::<T>(&p), &tr::<T>(&r))
            .unwrap()
            .to_f64();
        let (lo, up) = bounds_of::<T>(d, d, &jp, &jr);
        near("D4.18 bounds meet lower", lo, exact, t);
        near("D4.18 bounds meet upper", up, exact, t);
        let mut tro = zeros::<T>(q);
        choi_output_trace(d, d, &tz::<T>(&jp), &mut tro).unwrap();
        below(
            "D4.18 trace preserving",
            maxdiff(&fz(&tro), &eye(d)),
            0.0,
            t,
        );
        let kraus: Vec<Z> = (0..q)
            .flat_map(|k| {
                let c = p[k].sqrt();
                weyl_op(d, k / d, k % d)
                    .into_iter()
                    .map(move |z| (c * z.0, c * z.1))
            })
            .collect();
        below(
            "D4.18 Kraus Choi",
            maxdiff(&choi_k::<T>(d, d, &kraus), &jp),
            0.0,
            t,
        );
        s.obs.push(exact);
    }
}

fn d4_19<T: Float>(s: &mut Sw) {
    let t = tol::<T>(16.0);
    for i in 0..6 {
        let ph = s.phases(2 + i % 2, 0.6);
        let pt = tr::<T>(&ph);
        let w = T::from_f64(s.scalar(0.0, 1.0));
        near(
            "D4.19 one copy distance",
            unitary_diamond_copies_from_phases(&pt, 1).unwrap().to_f64(),
            unitary_diamond_from_phases(&pt).unwrap().to_f64(),
            t,
        );
        near(
            "D4.19 one copy probability",
            unitary_discrimination_copies_from_phases(w, &pt, 1)
                .unwrap()
                .to_f64(),
            unitary_discrimination_from_phases(w, &pt).unwrap().to_f64(),
            t,
        );
        let n = copies_for_perfect_discrimination(&pt).unwrap();
        let top = n.saturating_add(3).min(64);
        let mut last = 0.0;
        for k in 1..=top {
            let dk = unitary_diamond_copies_from_phases(&pt, k).unwrap().to_f64();
            below("D4.19 monotone", last, dk, t);
            let half = unitary_discrimination_copies_from_phases(T::from_f64(0.5), &pt, k)
                .unwrap()
                .to_f64();
            near("D4.19 half prior", half, 0.5 + dk / 4.0, t);
            if k >= n {
                near("D4.19 saturated", dk, 2.0, t);
            }
            last = dk;
        }
        for k in 2..=3_u32 {
            let mut sums = vec![0.0];
            for _ in 0..k {
                sums = sums
                    .iter()
                    .flat_map(|a| ph.iter().map(move |b| wrap(a + b)))
                    .collect();
            }
            if sums.len() <= 16 {
                let tensor = unitary_diamond_from_phases(&tr::<T>(&sums))
                    .unwrap()
                    .to_f64();
                near(
                    "D4.19 tensor phases",
                    unitary_diamond_copies_from_phases(&pt, k).unwrap().to_f64(),
                    tensor,
                    t,
                );
            }
        }
        for k in 1..=5 {
            s.obs
                .push(unitary_diamond_copies_from_phases(&pt, k).unwrap().to_f64());
        }
    }
}

fn check_discrimination(what: &str, f: &dyn Fn(f64, bool) -> f64, dist: f64, t: f64) {
    near(
        &format!("{what} half prior"),
        f(0.5, false),
        0.5 + dist / 4.0,
        t,
    );
    near(&format!("{what} prior 0"), f(0.0, false), 1.0, t);
    near(&format!("{what} prior 1"), f(1.0, false), 1.0, t);
    for w in [0.125, 0.3, 0.875] {
        near(&format!("{what} swap"), f(w, false), f(1.0 - w, true), t);
    }
}

fn d4_20<T: Float>(s: &mut Sw) {
    let t = tol::<T>(16.0);
    for n in [1, 2] {
        let k = 1 << (2 * n);
        let (p, q) = (tr::<T>(&s.probs(k)), tr::<T>(&s.probs(k)));
        let dist = pauli_channel_diamond(n, &p, &q).unwrap().to_f64();
        let f = |w: f64, swap: bool| {
            let (a, b) = if swap { (&q, &p) } else { (&p, &q) };
            pauli_channel_discrimination(T::from_f64(w), n, a, b)
                .unwrap()
                .to_f64()
        };
        check_discrimination("D4.20 Pauli", &f, dist, t);
        let eq = pauli_channel_discrimination(T::from_f64(0.3), n, &p, &p)
            .unwrap()
            .to_f64();
        near("D4.20 Pauli equal", eq, 0.7, t);
        s.obs.push(f(0.3, false));
    }
    for d in [2, 3, 4] {
        let (a, b) = (
            T::from_f64(s.scalar(0.0, 1.0)),
            T::from_f64(s.scalar(0.0, 1.0)),
        );
        let dist = depolarizing_diamond(d, a, b).unwrap().to_f64();
        let f = |w: f64, swap: bool| {
            let (x, y) = if swap { (b, a) } else { (a, b) };
            depolarizing_discrimination(T::from_f64(w), d, x, y)
                .unwrap()
                .to_f64()
        };
        check_discrimination("D4.20 depolarizing", &f, dist, t);
        near(
            "D4.20 depolarizing equal",
            depolarizing_discrimination(T::from_f64(0.3), d, a, a)
                .unwrap()
                .to_f64(),
            0.7,
            t,
        );
        s.obs.push(f(0.3, false));
    }
    for _ in 0..3 {
        let (p, q) = (s.probs(4), s.probs(4));
        let (a, b) = (tr::<T>(&lvec(&p)), tr::<T>(&lvec(&q)));
        let dist = qubit_ptm_diamond(&a, &b).unwrap().to_f64();
        let f = |w: f64, swap: bool| {
            let (x, y) = if swap { (&b, &a) } else { (&a, &b) };
            qubit_ptm_discrimination(T::from_f64(w), x, y)
                .unwrap()
                .to_f64()
        };
        check_discrimination("D4.20 PTM", &f, dist, t);
        near(
            "D4.20 PTM equal",
            qubit_ptm_discrimination(T::from_f64(0.3), &a, &a)
                .unwrap()
                .to_f64(),
            0.7,
            t,
        );
        s.obs.push(f(0.3, false));
    }
}

const D4_SEED: u64 = 0x5EED_D400_0000_0000;

fn d4_run<T: Float>(i: usize, s: &mut Sw) {
    COMMON32.with(|c| c.set(s.r32));
    match i {
        1 => d4_01::<T>(s),
        2 => d4_02::<T>(s),
        3 => d4_03::<T>(s),
        4 => d4_04::<T>(s),
        5 => d4_05::<T>(s),
        6 => d4_06::<T>(s),
        7 => d4_07::<T>(s),
        8 => d4_08::<T>(s),
        9 => d4_09::<T>(s),
        10 => d4_10::<T>(s),
        11 => d4_11::<T>(s),
        12 => d4_12::<T>(s),
        13 => d4_13::<T>(s),
        14 => d4_14::<T>(s),
        15 => d4_15::<T>(s),
        16 => d4_16::<T>(s),
        17 => d4_17::<T>(s),
        18 => d4_18::<T>(s),
        19 => d4_19::<T>(s),
        _ => d4_20::<T>(s),
    }
}

fn d4_sweep<T: Float>(i: usize) {
    let mut s = Sw::new(D4_SEED + u64::try_from(i).unwrap(), false);
    d4_run::<T>(i, &mut s);
    assert!(!s.log.is_empty() && !s.obs.is_empty());
}

macro_rules! d4_tests {
    ($($i:literal => $f32:ident, $f64:ident;)*) => {$(
        #[test]
        fn $f32() {
            d4_sweep::<f32>($i);
        }
        #[test]
        fn $f64() {
            d4_sweep::<f64>($i);
        }
    )*};
}

d4_tests! {
    1 => d4_01_eigen_f32, d4_01_eigen_f64;
    2 => d4_02_unitary_distance_f32, d4_02_unitary_distance_f64;
    3 => d4_03_pauli_distance_f32, d4_03_pauli_distance_f64;
    4 => d4_04_norms_f32, d4_04_norms_f64;
    5 => d4_05_helstrom_f32, d4_05_helstrom_f64;
    6 => d4_06_choi_f32, d4_06_choi_f64;
    7 => d4_07_bounds_f32, d4_07_bounds_f64;
    8 => d4_08_distance_bounds_f32, d4_08_distance_bounds_f64;
    9 => d4_09_witness_f32, d4_09_witness_f64;
    10 => d4_10_pure_witness_f32, d4_10_pure_witness_f64;
    11 => d4_11_unitary_discrimination_f32, d4_11_unitary_discrimination_f64;
    12 => d4_12_twirl_f32, d4_12_twirl_f64;
    13 => d4_13_gate_fidelity_f32, d4_13_gate_fidelity_f64;
    14 => d4_14_schatten_f32, d4_14_schatten_f64;
    15 => d4_15_state_fidelity_f32, d4_15_state_fidelity_f64;
    16 => d4_16_ptm_f32, d4_16_ptm_f64;
    17 => d4_17_process_fidelity_f32, d4_17_process_fidelity_f64;
    18 => d4_18_weyl_f32, d4_18_weyl_f64;
    19 => d4_19_copies_f32, d4_19_copies_f64;
    20 => d4_20_channel_discrimination_f32, d4_20_channel_discrimination_f64;
}

/// D4.21: every sweep (all 37 functions) on common f32-representable inputs; the f32 results
/// stay within the f32 tolerance of the f64 results, and each run passes its own checks.
#[test]
fn d4_21_f32_f64_agree() {
    for i in 1..=20 {
        let seed = D4_SEED + 0x100 + u64::try_from(i).unwrap();
        let (mut a, mut b) = (Sw::new(seed, true), Sw::new(seed, true));
        d4_run::<f32>(i, &mut a);
        d4_run::<f64>(i, &mut b);
        assert_eq!(a.log, b.log, "sweep {i}: inputs differ");
        assert_eq!(a.obs.len(), b.obs.len(), "sweep {i}");
        for (x, y) in a.obs.iter().zip(&b.obs) {
            near(
                &format!("D4.21 sweep {i}"),
                *x,
                *y,
                4.0 * tol::<f32>(y.abs()),
            );
        }
    }
}

/// The D4 inputs are not fixture inputs: every input vector holds a value that no argument of
/// tests/fixtures/ or tests/data/ holds, in f64 and after f32 rounding.
#[test]
fn d4_inputs_are_not_fixture_inputs() {
    let mut set64: std::collections::HashSet<u64> = std::collections::HashSet::default();
    let mut set32: std::collections::HashSet<u64> = std::collections::HashSet::default();
    let mut add = |a: Vec<f64>| {
        for x in a {
            set64.insert(x.to_bits());
            set32.insert(<f32 as Float>::from_f64(x).to_f64().to_bits());
        }
    };
    for f in ["values.tsv", "values_f32.tsv"] {
        let t = common::Table::read_file(f);
        let ca = t.col("args");
        for r in &t.rows {
            add(nums(&r[ca]));
        }
    }
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data")).unwrap() {
        let text = std::fs::read_to_string(f.unwrap().path()).unwrap();
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<&str> = lines.next().unwrap().split('\t').collect();
        if let Some(ca) = cols.iter().position(|c| *c == "args") {
            for l in lines {
                add(nums(l.split('\t').nth(ca).unwrap()));
            }
        }
    }
    assert!(set64.len() > 100, "fixture values read: {}", set64.len());
    let mut vectors = 0;
    for i in 1..=20 {
        for (seed, r32) in [
            (D4_SEED + u64::try_from(i).unwrap(), false),
            (D4_SEED + 0x100 + u64::try_from(i).unwrap(), true),
        ] {
            let mut s = Sw::new(seed, r32);
            d4_run::<f64>(i, &mut s);
            for v in &s.log {
                vectors += 1;
                assert!(
                    v.iter().any(|x| !set64.contains(&x.to_bits())),
                    "sweep {i}: f64 input repeats fixture values {v:?}"
                );
                assert!(
                    v.iter().any(|x| {
                        !set32.contains(&<f32 as Float>::from_f64(*x).to_f64().to_bits())
                    }),
                    "sweep {i}: f32 input repeats fixture values {v:?}"
                );
            }
        }
    }
    assert!(vectors > 500, "{vectors}");
}

/// F1: every fresh row must explain a missing upstream comparison instead of a bare dash.
#[test]
fn fresh_upstream_has_value_or_per_function_reason() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    ))
    .unwrap();
    let mut lines = text.lines();
    lines.next().unwrap();
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let at = |name: &str| {
        columns
            .iter()
            .position(|c| *c == name)
            .unwrap_or_else(|| panic!("missing upstream metadata column {name}"))
    };
    let (function, upstream, reason) = (at("function"), at("upstream"), at("upstream_reason"));
    let mut covered = std::collections::BTreeSet::new();
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), columns.len());
        covered.insert(row[function]);
        if row[upstream] == "-" {
            assert!(
                row[reason].starts_with(&format!("SKIPPED: {}: ", row[function])),
                "{}: missing per-function upstream reason",
                row[function]
            );
            assert!(
                row[reason].contains("no adapter") && row[reason].contains("no read locator"),
                "{}",
                row[reason]
            );
        } else {
            let values = nums(row[upstream]);
            assert!(!values.is_empty() && values.iter().all(|v| v.is_finite()));
            assert!(
                row[reason].starts_with("CHECKED: "),
                "missing upstream provenance"
            );
        }
    }
    assert_eq!(covered.len(), 37);
}

/// F1/F2/F3: the current assessment must retain evidence or an explicit repository limit.
#[test]
fn followup_ledger_covers_findings_and_limits() {
    let Ok(text) = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif/report.md"),
    ) else {
        println!("docs/sverif absent from this package: skipped");
        return;
    };
    let text = text
        .split_once("## Recheck 4: independent assessment")
        .expect("missing current assessment")
        .1;
    for id in [
        "F1-docs",
        "F1-bindings",
        "F1-upstream",
        "F1-versions",
        "F1-public-api",
        "F1-coverage",
        "F1-matlab",
        "F1-boundaries",
        "F1-absent",
        "F1-no-value",
        "F1-gate",
        "F2",
        "F3",
    ] {
        let prefix = format!("| {id} |");
        let rows: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "missing or duplicate follow-up {id}");
        let cells: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(
            matches!(cells[2], "closed" | "limit" | "deferred"),
            "{id}: no assessment disposition"
        );
        assert!(
            cells[3].len() > 40,
            "{id}: missing proof or repository limit"
        );
    }
}

/// The independent assessment must grade unresolved limits and list only open follow-ups.
#[test]
fn assessment_grade_matches_open_findings() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(report) = std::fs::read_to_string(root.join("docs/sverif/report.md")) else {
        println!("docs/sverif absent from this package: skipped");
        return;
    };
    let current = report
        .split_once("## Recheck 4: independent assessment")
        .expect("missing independent assessment")
        .1;
    let grades = ["A", "B", "C", "D", "F"];
    let mut worst = 0;
    let mut count = 0;
    for row in current
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6, "{row}");
        let (id, disposition, evidence, grade) = (cells[1], cells[2], cells[3], cells[4]);
        assert!(evidence.len() > 40, "{id}: missing evidence");
        if disposition == "closed" {
            assert_eq!(grade, "-", "{id}: closed finding has a grade");
        } else {
            assert!(
                matches!(disposition, "limit" | "deferred"),
                "{id}: {disposition}"
            );
            let rank = grades
                .iter()
                .position(|g| *g == grade)
                .expect("invalid grade");
            worst = worst.max(rank);
        }
        count += 1;
    }
    assert!(count >= 13, "missing finding ledger");
    if let Some(followups) = assessment_followups(root) {
        assessment_followups_match(current, &followups);
    }
    let summary: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(summary.len(), 4);
    assert_eq!(summary[0], "SVERIF:");
    assert_eq!(summary[1], grades[worst]);
    assert_eq!(
        summary[3].len(),
        40,
        "assessment must identify its base commit"
    );
    let table = report.split_once("## Recheck 1").unwrap().0;
    let gate = table
        .lines()
        .find(|line| line.starts_with("| D7.4 |"))
        .unwrap();
    assert!(
        gate.contains("| SKIPPED |"),
        "current gate must not claim a historical pass"
    );
}

/// Only an unpacked Cargo archive may omit the companion follow-up ledger.
fn assessment_followups(root: &std::path::Path) -> Option<String> {
    match std::fs::read_to_string(root.join("docs/sverif/followups.md")) {
        Ok(text) => Some(text),
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
            assert!(
                root.join("Cargo.toml.orig").is_file(),
                "the repository assessment requires docs/sverif/followups.md: {error}"
            );
            println!("follow-up ledger omitted from the unpacked package; checking report grade");
            None
        }
    }
}

/// The repository ledger contains exactly the unresolved findings and their grades.
fn assessment_followups_match(current: &str, followups: &str) {
    let mut unresolved = 0;
    for row in current
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding"))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let (id, disposition, grade) = (cells[1], cells[2], cells[4]);
        let prefix = format!("| {id} |");
        let open: Vec<_> = followups
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        if disposition == "closed" {
            assert!(open.is_empty(), "{id}: closed finding is still a follow-up");
        } else {
            unresolved += 1;
            assert_eq!(open.len(), 1, "{id}: missing or duplicate open follow-up");
            let fields: Vec<_> = open[0].split('|').map(str::trim).collect();
            assert_eq!(fields[2], grade, "{id}: follow-up grade differs");
        }
    }
    let listed = followups
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding"))
        .count();
    assert_eq!(listed, unresolved, "unassessed follow-up finding");
}
