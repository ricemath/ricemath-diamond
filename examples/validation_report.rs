//! Deterministic route O/X fixture validation through the crate root, for both float types.

#[expect(
    dead_code,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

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

fn results<T: Float>() -> BTreeMap<String, String> {
    let table = common::Table::read::<T>();
    let (cf, ce, ck) = (table.col("function"), table.col("error"), table.col("k"));
    let names: BTreeSet<_> = table.rows.iter().map(|r| field(r, cf)).collect();
    assert_eq!(names.len(), 23, "expected fixtures for all 23 functions");
    names.into_iter().map(|name| {
        let replay = common::replay::<T, _>(name, |_, i, a| evaluate(name, i, a));
        let k = table.rows.iter()
            .filter(|r| field(r, cf) == name && field(r, ce) == "-")
            .map(|r| common::num(field(r, ck))).fold(0.0_f64, f64::max);
        (name.to_owned(), format!(
            "{{\"error_rows\": {}, \"k\": {k:.0}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}",
            replay.error_rows, replay.rows, replay.worst, replay.x_rows
        ))
    }).collect()
}

fn report() -> String {
    let f32_results = results::<f32>();
    let f64_results = results::<f64>();
    assert!(f32_results.keys().eq(f64_results.keys()));
    let mut lines = Vec::new();
    for (name, f32_result) in &f32_results {
        if let Some(f64_result) = f64_results.get(name) {
            lines.push(format!(
                "  \"{name}\": {{\"f32\": {f32_result}, \"f64\": {f64_result}}}"
            ));
        }
    }
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // The replay helper prints failed rows through its panic diagnostic. Convert that failure
    // to exit code 1, and only write JSON after every row has passed.
    let output = std::panic::catch_unwind(report)
        .map_err(|_| io::Error::other("fixture validation failed"))?;
    io::stdout().lock().write_all(output.as_bytes())?;
    Ok(())
}
