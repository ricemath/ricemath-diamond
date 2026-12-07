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
    let report = include_str!("../docs/sverif/report.md");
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

/// Turns `snake_case` into `lowerCamelCase`.
fn lower_camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn binding_inventory_names_usage_example_per_function() {
    let report = include_str!("../docs/sverif/report.md");
    let section = report
        .split_once("## Binding example inventory (R3-5)")
        .expect("binding example inventory section")
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let core: Vec<&str> = report
        .split_once("| Core function | Go cgo | Pure Go replay suite |")
        .unwrap()
        .1
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_prefix("| `")?.split('`').next())
        .collect();
    assert_eq!(core.len(), 37);
    let root = env!("CARGO_MANIFEST_DIR");
    let mut seen = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `")) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        assert_eq!(cols.len(), 10, "{line}");
        let name = cols[1].trim_matches('`');
        seen.push(name);
        let names = [name.to_string(), lower_camel(name)];
        for cell in &cols[2..9] {
            for path in cell.split(" / ").map(|p| p.trim_matches('`')) {
                if path == "absent" {
                    continue;
                }
                let text = std::fs::read_to_string(format!("{root}/{path}"))
                    .unwrap_or_else(|_| panic!("{name}: missing example file {path}"));
                // The wasm replay calls functions by number, so only its presence is checked.
                if path.starts_with("wasm/") || path.starts_with("go/") && !path.contains("cgo") {
                    continue;
                }
                assert!(
                    names.iter().any(|n| text.contains(n.as_str())),
                    "{name}: not used in {path}"
                );
            }
        }
    }
    assert_eq!(
        seen, core,
        "binding inventory must list every function in order"
    );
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
