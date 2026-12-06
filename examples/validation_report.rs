//! Deterministic route O/X fixture validation through the crate root, for both float types.

// The report uses fallible fixture I/O; the test-only helper remains in tests/common.
mod common {
    use super::field;
    use std::fs;
    use std::io::{self, Write};
    use std::path::PathBuf;

    use ricemath_diamond::{Complex, Error, Float};

    /// One fixture file: the column names and the data rows (the header lines `#` are skipped).
    pub(crate) struct Table {
        pub(crate) name: String,
        pub(crate) columns: Vec<String>,
        pub(crate) rows: Vec<Vec<String>>,
    }

    impl Table {
        /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
        pub(crate) fn read<T: Float>() -> io::Result<Self> {
            if T::MANTISSA_DIGITS == 53 {
                Self::read_file("values.tsv")
            } else {
                Self::read_file("values_f32.tsv")
            }
        }

        /// Reads `tests/fixtures/<name>`.
        pub(crate) fn read_file(name: &str) -> io::Result<Self> {
            let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
                .iter()
                .collect();
            let text = fs::read_to_string(&path)?;
            Self::parse(name, &text)
        }

        /// Parses the fixture table, rejecting incomplete rows.
        pub(super) fn parse(name: &str, text: &str) -> io::Result<Self> {
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or_else(|| io::Error::other(format!("{name}: no column line")))?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows: Vec<Vec<String>> = lines
                .map(|l| {
                    let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                    if f.len() != columns.len() {
                        return Err(io::Error::other(format!("{name}: bad row {l:?}")));
                    }
                    Ok(f)
                })
                .collect::<io::Result<_>>()?;
            Ok(Self {
                name: name.to_string(),
                columns,
                rows,
            })
        }

        /// The index of a column.
        pub(crate) fn col(&self, column: &str) -> io::Result<usize> {
            self.columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| io::Error::other(format!("{}: no column {column}", self.name)))
        }
    }

    /// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
    pub(crate) fn num(field: &str) -> io::Result<f64> {
        field
            .parse()
            .map_err(|e| io::Error::other(format!("bad number {field:?}: {e}")))
    }

    /// The numbers of a field with `;` between them (`-` is none).
    pub(crate) fn nums(field: &str) -> io::Result<Vec<f64>> {
        if field == "-" {
            return Ok(Vec::new());
        }
        field.split(';').map(num).collect()
    }

    /// The integer arguments of the field `ints` (`-` is none).
    pub(crate) fn ints(field: &str) -> io::Result<Vec<usize>> {
        if field == "-" {
            return Ok(Vec::new());
        }
        field
            .split(';')
            .map(|v| {
                v.parse()
                    .map_err(|e| io::Error::other(format!("bad integer {v:?}: {e}")))
            })
            .collect()
    }

    /// The float arguments of the field `args`, rounded to `T` (exact: every argument is an f32
    /// value).
    pub(crate) fn args<T: Float>(field: &str) -> io::Result<Vec<T>> {
        Ok(nums(field)?.into_iter().map(T::from_f64).collect())
    }

    /// `err <= bound` (false for NaN): the form of every bound check of the helper.
    pub(crate) fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    /// The machine epsilon of `T` as `f64`.
    pub(crate) fn eps<T: Float>() -> f64 {
        T::EPSILON.to_f64()
    }

    /// Complex entries from re, im pairs (a last odd value is dropped).
    pub(crate) fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
        a.chunks_exact(2)
            .filter_map(|p| match p {
                [re, im] => Some(Complex::new(*re, *im)),
                _ => None,
            })
            .collect()
    }

    /// Re, im pairs of complex entries.
    pub(crate) fn flat<T: Float>(z: &[Complex<T>]) -> Vec<T> {
        z.iter().flat_map(|c| [c.re, c.im]).collect()
    }

    /// The first `n` values and the rest (`n` is cut to the length).
    pub(crate) fn split<T>(a: &[T], n: usize) -> (&[T], &[T]) {
        a.split_at(n.min(a.len()))
    }

    /// `n` complex zeros (an output slice).
    pub(crate) fn zeros<T: Float>(n: usize) -> Vec<Complex<T>> {
        vec![Complex::zero(); n]
    }

    /// What a replay did. A test compares the counts with the numbers of the fixture.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(crate) struct Report {
        /// The rows of the function.
        pub(crate) rows: usize,
        /// The rows that must give an error (`NoValue` or `InvalidInput`).
        pub(crate) error_rows: usize,
        /// The rows with a route X value.
        pub(crate) x_rows: usize,
        /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
        pub(crate) worst: f64,
    }

    /// The largest `|a_i - b_i|` (infinite for different lengths).
    fn max_diff(a: &[f64], b: &[f64]) -> f64 {
        if a.len() != b.len() {
            return f64::INFINITY;
        }
        a.iter()
            .zip(b)
            .fold(0.0, |m: f64, (x, y)| m.max((x - y).abs()))
    }

    /// Replays every row of `function` through `f(variant, ints, args)`.
    ///
    /// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
    ///   `Error::InvalidInput` with that name.
    /// - Route O, other rows: the result has as many values as `o`, and
    ///   `max_i |y_i - o_i| <= k * eps * scale`.
    /// - Route X: `max_i |y_i - x_i| <= k * eps * scale + max_i |x_i - o_i|` where the row has `x`.
    pub(crate) fn replay<T: Float, F: Fn(&str, &[usize], &[T]) -> Result<Vec<T>, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let t = Table::read::<T>()?;
        let (cf, cv, cc, ci, ca) = (
            t.col("function")?,
            t.col("variant")?,
            t.col("case")?,
            t.col("ints")?,
            t.col("args")?,
        );
        let (ce, co, cs, ck, cx) = (
            t.col("error")?,
            t.col("o")?,
            t.col("scale")?,
            t.col("k")?,
            t.col("x")?,
        );
        let mut report = Report::default();
        let mut failures = Vec::new();
        for r in t.rows.iter().filter(|r| field(r, cf) == function) {
            report.rows += 1;
            let a = args::<T>(field(r, ca))?;
            let at = format!(
                "{} {function} variant={} case={} ints={}",
                t.name,
                field(r, cv),
                field(r, cc),
                field(r, ci)
            );
            let got = f(field(r, cv), &ints(field(r, ci))?, &a);
            let error = field(r, ce);
            if error != "-" {
                report.error_rows += 1;
                let ok = match error.strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => matches!(got, Err(Error::NoValue { .. })),
                };
                if !ok {
                    failures.push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            let o = nums(field(r, co))?;
            let y: Vec<f64> = match got {
                Ok(y) => y.iter().map(|v| v.to_f64()).collect(),
                Err(err) => {
                    failures.push(format!("{at}: expected a value, got the error {err:?}"));
                    continue;
                }
            };
            let unit = eps::<T>() * num(field(r, cs))?;
            let bound = num(field(r, ck))? * unit;
            let err = max_diff(&y, &o);
            report.worst = report.worst.max(err / unit);
            if !within(err, bound) {
                failures.push(format!(
                    "{at}: route O: error {err:e}, bound {bound:e} ({} values, oracle {})",
                    y.len(),
                    o.len()
                ));
            }
            if field(r, cx) != "-" {
                let x = nums(field(r, cx))?;
                report.x_rows += 1;
                if !within(max_diff(&y, &x), bound + max_diff(&x, &o)) {
                    failures.push(format!("{at}: route X: error {:e}", max_diff(&y, &x)));
                }
            }
        }
        assert!(report.rows > 0, "{}: no rows of {function}", t.name);
        if !failures.is_empty() {
            return Err(io::Error::other(format!(
                "{}: {} failed rows:\n{}",
                t.name,
                failures.len(),
                failures.join("\n")
            )));
        }
        writeln!(io::stderr().lock(), "{} {function}: {report:?}", t.name)?;
        Ok(report)
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use ricemath_diamond::{
    Error, Float, average_gate_fidelity, choi_from_kraus, choi_of_unitary, choi_output_trace,
    depolarizing_diamond, diamond_bounds, diamond_distance_bounds, diamond_lower_at,
    diamond_lower_product, helstrom_success, hermitian_eigen, hermitian_eigenvalues, operator_norm,
    pauli_channel_diamond, pauli_diagonal_diamond, pauli_twirl, psd_sqrt, qubit_ptm_diamond,
    trace_norm, unitary_diamond_from_phases, unitary_diamond_qubit,
    unitary_discrimination_from_phases, unitary_discrimination_qubit,
};

fn scalar<T: Float>(a: &[T]) -> T {
    a.first().copied().unwrap_or(T::NAN)
}

// The argument layouts and output flattening match tests/<module>.rs.
fn evaluate<T: Float>(name: &str, i: &[usize], a: &[T]) -> Result<Vec<T>, Error> {
    let d = i.first().copied().unwrap_or(0);
    let e = i.get(1).copied().unwrap_or(0);
    let value = match name {
        "pauli_diagonal_diamond" => pauli_diagonal_diamond(d, a)?,
        "pauli_channel_diamond" => {
            let (p, q) = common::split(a, 4_usize.pow(u32::try_from(d).unwrap_or(0)));
            pauli_channel_diamond(d, p, q)?
        }
        "qubit_ptm_diamond" => {
            let (p, q) = common::split(a, 3);
            qubit_ptm_diamond(p, q)?
        }
        "depolarizing_diamond" => {
            depolarizing_diamond(d, scalar(a), a.get(1).copied().unwrap_or(T::NAN))?
        }
        "trace_norm" => trace_norm(d, &common::cm(a))?,
        "operator_norm" => operator_norm(d, &common::cm(a))?,
        "helstrom_success" => {
            let (w, rest) = common::split(a, 1);
            let (r, s) = common::split(rest, 2 * d * d);
            helstrom_success(d, scalar(w), &common::cm(r), &common::cm(s))?
        }
        "diamond_bounds" | "diamond_distance_bounds" => {
            let b = if name == "diamond_bounds" {
                diamond_bounds(d, e, &common::cm(a))?
            } else {
                let (j, k) = common::split(a, 2 * (d * e).pow(2));
                diamond_distance_bounds(d, e, &common::cm(j), &common::cm(k))?
            };
            return Ok(vec![b.lower, b.upper]);
        }
        "diamond_lower_at" | "diamond_lower_product" => {
            let (j, input) = common::split(a, 2 * (d * e).pow(2));
            if name == "diamond_lower_at" {
                diamond_lower_at(d, e, &common::cm(j), &common::cm(input))?
            } else {
                diamond_lower_product(d, e, &common::cm(j), &common::cm(input))?
            }
        }
        "unitary_diamond_from_phases" => unitary_diamond_from_phases(a)?,
        "unitary_diamond_qubit" => {
            let (u, v) = common::split(a, 8);
            unitary_diamond_qubit(&common::cm(u), &common::cm(v))?
        }
        "unitary_discrimination_from_phases" => {
            let (w, p) = common::split(a, 1);
            unitary_discrimination_from_phases(scalar(w), p)?
        }
        "unitary_discrimination_qubit" => {
            let (w, rest) = common::split(a, 1);
            let (u, v) = common::split(rest, 8);
            unitary_discrimination_qubit(scalar(w), &common::cm(u), &common::cm(v))?
        }
        "average_gate_fidelity" => average_gate_fidelity(d, &common::cm(a))?,
        _ => return matrix_result(name, d, e, a),
    };
    Ok(vec![value])
}

fn matrix_result<T: Float>(name: &str, d: usize, e: usize, a: &[T]) -> Result<Vec<T>, Error> {
    let input = common::cm(a);
    let size = match name {
        "choi_from_kraus" => (d * e).pow(2),
        "choi_of_unitary" => d.pow(4),
        _ => d * d,
    };
    let mut out = common::zeros(size);
    match name {
        "choi_from_kraus" => choi_from_kraus(d, e, &input, &mut out)?,
        "choi_of_unitary" => choi_of_unitary(d, &input, &mut out)?,
        "choi_output_trace" => choi_output_trace(d, e, &input, &mut out)?,
        "psd_sqrt" => psd_sqrt(d, &input, &mut out)?,
        "hermitian_eigen" | "hermitian_eigenvalues" => {
            let mut values = vec![T::ZERO; d.min(64)];
            if name == "hermitian_eigen" {
                hermitian_eigen(d, &input, &mut values, &mut out)?;
            } else {
                hermitian_eigenvalues(d, &input, &mut values)?;
            }
            return Ok(values);
        }
        "pauli_twirl" => {
            let mut probabilities = vec![T::ZERO; 16];
            pauli_twirl(d, &input, &mut probabilities)?;
            probabilities.truncate(4_usize.pow(u32::try_from(d).unwrap_or(0)));
            return Ok(probabilities);
        }
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown report function",
            });
        }
    }
    Ok(common::flat(&out))
}

fn field(row: &[String], col: usize) -> &str {
    row.get(col).map_or("-", String::as_str)
}

fn results<T: Float>() -> io::Result<BTreeMap<String, String>> {
    let table = common::Table::read::<T>()?;
    let (cf, ce, ck) = (table.col("function")?, table.col("error")?, table.col("k")?);
    let names: BTreeSet<_> = table.rows.iter().map(|r| field(r, cf)).collect();
    assert_eq!(names.len(), 23, "expected fixtures for all 23 functions");
    names.into_iter().map(|name| {
        let replay = common::replay::<T, _>(name, |_, i, a| evaluate(name, i, a))?;
        let k = table.rows.iter()
            .filter(|r| field(r, cf) == name && field(r, ce) == "-")
            .map(|r| common::num(field(r, ck)))
            .try_fold(0.0_f64, |k, value| value.map(|value| k.max(value)))?;
        Ok((name.to_owned(), format!(
            "{{\"error_rows\": {}, \"k\": {k:.0}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}",
            replay.error_rows, replay.rows, replay.worst, replay.x_rows
        )))
    }).collect()
}

fn report() -> io::Result<String> {
    let f32_results = results::<f32>()?;
    let f64_results = results::<f64>()?;
    assert!(f32_results.keys().eq(f64_results.keys()));
    let mut lines = Vec::new();
    for (name, f32_result) in &f32_results {
        if let Some(f64_result) = f64_results.get(name) {
            lines.push(format!(
                "  \"{name}\": {{\"f32\": {f32_result}, \"f64\": {f64_result}}}"
            ));
        }
    }
    Ok(format!("{{\n{}\n}}\n", lines.join(",\n")))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // Only write JSON after every row has passed.
    let output = report()?;
    io::stdout().lock().write_all(output.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{common, report};

    #[test]
    fn report_matches_committed_json() -> std::io::Result<()> {
        // Given both fixture types, when replayed, then the report stays byte-identical.
        assert_eq!(report()?, include_str!("../docs/validation-report.json"));
        Ok(())
    }

    #[test]
    fn malformed_fixture_data_returns_errors() -> std::io::Result<()> {
        // Given malformed data, when parsed, then failures are returned without a panic.
        assert!(common::Table::parse("empty", "# only a comment\n").is_err());
        assert!(common::Table::parse("short", "a\tb\nvalue\n").is_err());
        let table = common::Table::parse("valid", "a\tb\nx\ty\n")?;
        assert!(table.col("missing").is_err());
        assert!(common::num("bad").is_err());
        assert!(common::nums("1;bad").is_err());
        assert!(common::ints("-1").is_err());
        assert!(common::args::<f32>("bad").is_err());
        assert!(common::nums("-")?.is_empty());
        assert!(common::ints("-")?.is_empty());
        Ok(())
    }

    #[test]
    fn replay_rejects_wrong_results() {
        // Given incorrect values or error kinds, when replayed, then validation fails.
        for wrong in [
            Ok(Vec::new()),
            Err(ricemath_diamond::Error::NoValue { reason: "test" }),
        ] {
            let result =
                common::replay::<f64, _>("unitary_diamond_from_phases", |_, _, _| wrong.clone());
            assert!(result.is_err_and(|err| err.to_string().contains("failed rows")));
        }
    }
}
