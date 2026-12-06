//! Replay routes O and X of `schatten_norm` and `state_fidelity`, and route P properties.

#[cfg(test)]
mod common;

use common::Table;
use ricemath_diamond::norms::{operator_norm, schatten_norm, state_fidelity, trace_norm};
use ricemath_diamond::{Complex, Error, Float};

/// Replays the rows of `function` in a fixture file of `tests/data/`; returns
/// (rows, error rows, x rows).
fn replay_file<T: Float>(
    file: &str,
    function: &str,
    f: impl Fn(usize, &[T]) -> Result<T, Error>,
) -> (usize, usize, usize) {
    let t = Table::read_file(file);
    let (cf, cc, ci, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("ints"),
        t.col("args"),
    );
    let (ce, co, cs, ck, cx) = (
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        rows += 1;
        let at = format!("{file} {function} case={} ints={}", r[cc], r[ci]);
        let got = f(common::ints(&r[ci])[0], &common::args::<T>(&r[ca]));
        if r[ce] != "-" {
            errors += 1;
            let want = r[ce].strip_prefix("InvalidInput:").unwrap_or("?");
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        let Ok(y) = got.map(Float::to_f64) else {
            failures.push(format!("{at}: expected a value"));
            continue;
        };
        let o = common::num(&r[co]);
        let bound = common::num(&r[ck]) * common::eps::<T>() * common::num(&r[cs]);
        if !common::within((y - o).abs(), bound) {
            failures.push(format!("{at}: route O: y {y:e}, o {o:e}, bound {bound:e}"));
        }
        if r[cx] != "-" {
            xs += 1;
            let x = common::num(&r[cx]);
            if !common::within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: y {y:e}, x {x:e}"));
            }
        }
    }
    common::finish(file, &failures);
    (rows, errors, xs)
}

fn replay_all<T: Float>(file: &str) {
    let r = replay_file::<T>(file, "schatten_norm", |d, a| {
        let (m, p) = common::split(a, a.len().saturating_sub(1));
        schatten_norm(d, &common::cm(m), p.first().copied().unwrap_or(T::ZERO))
    });
    assert_eq!(r, (85, 5, 80));
    let r = replay_file::<T>(file, "state_fidelity", |d, a| {
        let (rho, sigma) = common::split(a, 2 * d * d);
        state_fidelity(d, &common::cm(rho), &common::cm(sigma))
    });
    assert_eq!(r, (23, 7, 16));
}

#[test]
fn replay_f64() {
    replay_all::<f64>("../data/fidelity.tsv");
}

#[test]
fn replay_f32() {
    replay_all::<f32>("../data/fidelity_f32.tsv");
}

/// (case, d, matrix a or rho, then the rest) of the value rows of a function in the f64 file.
/// One input row: case, dimension, first matrix, the rest of the arguments.
type Input = (String, usize, Vec<Complex<f64>>, Vec<f64>);

fn inputs(function: &str) -> Vec<Input> {
    let t = Table::read_file("../data/fidelity.tsv");
    let (cf, cc, ci, ca, ce) = (
        t.col("function"),
        t.col("case"),
        t.col("ints"),
        t.col("args"),
        t.col("error"),
    );
    t.rows
        .iter()
        .filter(|r| r[cf] == function && r[ce] == "-")
        .map(|r| {
            let d = common::ints(&r[ci])[0];
            let a = common::nums(&r[ca]);
            let (m, rest) = common::split(&a, 2 * d * d);
            (r[cc].clone(), d, common::cm(m), rest.to_vec())
        })
        .collect()
}

fn rel(a: f64, b: f64, k: f64) -> bool {
    common::within(
        (a - b).abs(),
        k * f64::EPSILON * b.abs().max(f64::MIN_POSITIVE),
    )
}

#[test]
fn p_one_is_the_trace_norm_and_p_two_the_frobenius_norm() {
    let mut n = 0;
    for (case, d, a, p) in inputs("schatten_norm") {
        let at = format!("{case} d={d} p={p:?}");
        let (s, t) = (schatten_norm(d, &a, p[0]), trace_norm(d, &a));
        if p[0].to_bits() == 1.0_f64.to_bits() {
            assert!(rel(s.unwrap(), t.unwrap(), 16.0), "{at}");
            n += 1;
        }
        if p[0].to_bits() == 2.0_f64.to_bits() {
            let f = a
                .iter()
                .map(|z| z.re * z.re + z.im * z.im)
                .sum::<f64>()
                .sqrt();
            assert!(rel(s.unwrap(), f, 64.0), "{at}");
            n += 1;
        }
    }
    assert_eq!(n, 32);
}

#[test]
fn schatten_norm_does_not_increase_with_p_and_bounds_the_operator_norm() {
    let all = inputs("schatten_norm");
    for g in all.chunks(5) {
        let (d, a) = (g[0].1, &g[0].2);
        let op = operator_norm(d, a).unwrap();
        let v: Vec<f64> = g
            .iter()
            .map(|x| schatten_norm(d, a, x.3[0]).unwrap())
            .collect();
        for w in v.windows(2) {
            assert!(
                w[1] <= w[0] * (1.0 + 16.0 * f64::EPSILON),
                "{} {v:?}",
                g[0].0
            );
        }
        assert!(
            v.iter().all(|&x| x >= op * (1.0 - 16.0 * f64::EPSILON)),
            "{} {v:?}",
            g[0].0
        );
    }
}

/// The full matrix `a - b` of two row-major matrices.
fn diff(a: &[Complex<f64>], b: &[Complex<f64>]) -> Vec<Complex<f64>> {
    a.iter().zip(b).map(|(x, y)| *x - *y).collect()
}

#[test]
fn fidelity_properties() {
    let mut pure = 0;
    for (case, d, rho, rest) in inputs("state_fidelity") {
        let sigma = common::cm(&rest);
        let at = format!("{case} d={d}");
        let tol = if case == "generic" {
            256.0 * f64::EPSILON
        } else {
            1e-6
        };
        let f = state_fidelity(d, &rho, &sigma).unwrap();
        let g = state_fidelity(d, &sigma, &rho).unwrap();
        assert!(
            common::within((f - g).abs(), tol),
            "symmetric {at}: {f} {g}"
        );
        // F(rho, rho) = (Tr rho)^2, which is 1 up to the f32 rounding of the fixture trace.
        let same = state_fidelity(d, &rho, &rho).unwrap();
        let tr = (0..d)
            .map(|i| rho.get(i * d + i).map_or(0.0, |z| z.re))
            .sum::<f64>();
        assert!(
            common::within((same - tr * tr).abs(), tol),
            "F(rho, rho) {at}: {same}"
        );
        if case == "pure" {
            // <psi|sigma|psi> = Tr(rho sigma) for rho = |psi><psi|.
            let tr: f64 = rho
                .iter()
                .zip(&sigma)
                .map(|(r, s)| r.re * s.re + r.im * s.im)
                .sum();
            assert!(common::within((f - tr).abs(), tol), "pure {at}: {f} {tr}");
            pure += 1;
        }
        let dist = trace_norm(d, &diff(&rho, &sigma)).unwrap() / 2.0;
        assert!(1.0 - f.sqrt() <= dist + tol, "lower {at}: {f} {dist}");
        assert!(
            dist <= (1.0 - f).max(0.0).sqrt() + tol,
            "upper {at}: {f} {dist}"
        );
    }
    assert_eq!(pure, 4);
}
