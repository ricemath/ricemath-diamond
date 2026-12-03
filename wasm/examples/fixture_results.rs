//! Native results of every fixture row, for the replay under Node (`wasm/tests/replay.mjs`).
//!
//! Stdout: one line per row, `R`, type (`f64` or `f32`), function number, case, the flat argument list,
//! the results, the status and the detail field (`-` for none), separated by tabs; lists are 16 hex digits
//! of `to_bits` separated by `,` (`-` for an empty list). The last line is `END <count>`.
//! A row without an error must give a value, a row with an error the error of its column.
//! A wrong call is a failure: the message goes to stderr and the exit code is 1.
use core::fmt::Write as _;
use ricemath_diamond::Error;
use ricemath_diamond_capi::fault_of;
use ricemath_diamond_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

/// The fixture files: name, text, type of the file.
const FILES: [(&str, &str, bool); 12] = [
    (
        "values",
        include_str!("../../tests/fixtures/values.tsv"),
        false,
    ),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        true,
    ),
    ("copies", include_str!("../../tests/data/copies.tsv"), false),
    (
        "copies_f32",
        include_str!("../../tests/data/copies_f32.tsv"),
        true,
    ),
    (
        "fidelity",
        include_str!("../../tests/data/fidelity.tsv"),
        false,
    ),
    (
        "fidelity_f32",
        include_str!("../../tests/data/fidelity_f32.tsv"),
        true,
    ),
    (
        "pdiscrim",
        include_str!("../../tests/data/pdiscrim.tsv"),
        false,
    ),
    (
        "pdiscrim_f32",
        include_str!("../../tests/data/pdiscrim_f32.tsv"),
        true,
    ),
    ("ptm", include_str!("../../tests/data/ptm.tsv"), false),
    (
        "ptm_f32",
        include_str!("../../tests/data/ptm_f32.tsv"),
        true,
    ),
    ("weyl", include_str!("../../tests/data/weyl.tsv"), false),
    (
        "weyl_f32",
        include_str!("../../tests/data/weyl_f32.tsv"),
        true,
    ),
];
/// Excluded rows: the rows of `weyl_channel_choi` with variant `short` in `weyl` and `weyl_f32`
/// (a zero-length output buffer is not expressible in the numbered call).
const EXCLUDED: [&str; 2] = ["weyl", "weyl_f32"];
/// Source of the module: the names of the arguments (the position in an error code).
const LIB: &str = include_str!("../src/lib.rs");

/// A count as a float.
fn n(x: usize) -> f64 {
    f64::from(u32::try_from(x).unwrap_or(u32::MAX))
}
fn cat(parts: &[&[f64]]) -> Vec<f64> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}
fn nums(field: &str) -> Result<Vec<f64>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field
        .split(';')
        .map(|v| v.parse().map_err(|e| format!("bad number {v:?}: {e}")))
        .collect()
}
fn ints(field: &str) -> Result<Vec<usize>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field
        .split(';')
        .map(|v| v.parse().map_err(|e| format!("bad integer {v:?}: {e}")))
        .collect()
}
/// The flat argument list of the numbered call for a row: the integers, the leading floats, the
/// length prefixes of the lists that are not the last, then the lists.
fn build(f: &str, i: &[usize], a: &[f64]) -> Vec<f64> {
    let u0 = i.first().copied().unwrap_or(0);
    let u1 = i.get(1).copied().unwrap_or(0);
    let (i0, i1) = (n(u0), n(u1));
    let w = a.first().copied().unwrap_or(0.0);
    let rest = a.get(1..).unwrap_or(&[]);
    let cut = |k: usize| a.len().min(k);
    let cut_rest = |k: usize| rest.len().min(k);
    let square = u0.saturating_mul(u0);
    let pair = u0.saturating_mul(u1);
    let pair2 = pair.saturating_mul(pair).saturating_mul(2);
    match f {
        "pauli_diagonal_diamond"
        | "hermitian_eigenvalues"
        | "hermitian_eigen"
        | "psd_sqrt"
        | "trace_norm"
        | "operator_norm"
        | "choi_of_unitary"
        | "pauli_twirl"
        | "average_gate_fidelity"
        | "pauli_transfer_matrix"
        | "process_fidelity"
        | "unitarity"
        | "weyl_channel_choi"
        | "depolarizing_diamond"
        | "dephasing_diamond"
        | "unitary_diamond_copies_from_phases" => cat(&[&[i0], a]),
        "pauli_channel_diamond" => {
            let m = 4_usize.saturating_pow(u32::try_from(u0).unwrap_or(u32::MAX));
            cat(&[&[i0, n(cut(m))], a])
        }
        "qubit_ptm_diamond" => cat(&[&[n(cut(3))], a]),
        "unitary_diamond_qubit" => cat(&[&[n(cut(8) / 2)], a]),
        "unitary_discrimination_qubit" => cat(&[&[w, n(cut_rest(8) / 2)], rest]),
        "helstrom_success" => cat(&[&[i0, w, n(cut_rest(square.saturating_mul(2)) / 2)], rest]),
        "choi_from_kraus" | "choi_output_trace" | "diamond_bounds" => cat(&[&[i0, i1], a]),
        "diamond_distance_bounds" | "diamond_lower_at" | "diamond_lower_product" => {
            cat(&[&[i0, i1, n(cut(pair2) / 2)], a])
        }
        "schatten_norm" => {
            let (m, p) = a.split_at(a.len().saturating_sub(1));
            cat(&[&[i0, p.first().copied().unwrap_or(0.0)], m])
        }
        "state_fidelity" => cat(&[&[i0, n(cut(square.saturating_mul(2)) / 2)], a]),
        "weyl_channel_diamond" => cat(&[&[i0, n(cut(square))], a]),
        "unitary_discrimination_copies_from_phases" | "depolarizing_discrimination" => {
            cat(&[&[w, i0], rest])
        }
        "pauli_channel_discrimination" => cat(&[&[w, i0, n(rest.len() / 2)], rest]),
        "qubit_ptm_discrimination" => cat(&[&[w, n(cut_rest(3))], rest]),
        // unitary_diamond_from_phases, unitary_discrimination_from_phases, copies_for_perfect_discrimination
        _ => a.to_vec(),
    }
}
/// The argument names of each function, from the table `PARAMS` of the module.
fn params() -> Vec<&'static str> {
    let table = LIB
        .split("const PARAMS")
        .nth(1)
        .and_then(|t| t.split_once("= ["))
        .map_or("", |t| t.1);
    table
        .split("];")
        .next()
        .unwrap_or("")
        .split('"')
        .skip(1)
        .step_by(2)
        .collect()
}
fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    parts.join(",")
}
/// The text of the detail field of an error.
fn field_of(e: &Error, names: &[&str]) -> (i32, String) {
    let d = fault_of(e, names).detail();
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .flat_map(|c| c.to_ne_bytes())
        .collect();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    (
        d.code,
        if text.is_empty() {
            "-".to_string()
        } else {
            text
        },
    )
}
/// One row: the `R` line, or the reason that the row fails.
fn row(
    file: &str,
    wide: bool,
    cols: &[&str],
    line: &str,
    params: &[&str],
) -> Result<Option<String>, String> {
    let f: Vec<&str> = line.split('\t').collect();
    if f.len() != cols.len() {
        return Err("wrong number of fields".to_string());
    }
    let get = |c: &str| {
        cols.iter()
            .position(|x| *x == c)
            .and_then(|p| f.get(p).copied())
            .ok_or(format!("no column {c}"))
    };
    let (name, case, error) = (get("function")?, get("case")?, get("error")?);
    if get("variant")? == "short" && name == "weyl_channel_choi" && EXCLUDED.contains(&file) {
        return Ok(None);
    }
    let number = FUNCTION_NAMES
        .iter()
        .position(|c| c.to_str() == Ok(name))
        .ok_or(format!("unknown function {name}"))?;
    let args = build(name, &ints(get("ints")?)?, &nums(get("args")?)?);
    let mut out = Vec::new();
    let number32 = u32::try_from(number).map_err(|e| e.to_string())?;
    let res = if wide {
        call::<f32>(number32, &args, &mut out)
    } else {
        call::<f64>(number32, &args, &mut out)
    };
    let names: Vec<&str> = params
        .get(number)
        .map_or_else(Vec::new, |p| p.split_whitespace().collect());
    let (status, detail) = match (&res, error) {
        (Ok(()), "-") => (0, "-".to_string()),
        (Err(Fault::Core(e @ Error::NoValue { .. })), "NoValue") => field_of(e, &names),
        (Err(Fault::Core(e @ Error::InvalidInput { name: got, .. })), _)
            if error.strip_prefix("InvalidInput:") == Some(got) =>
        {
            field_of(e, &names)
        }
        _ => return Err(format!("expected {error}, got {res:?}")),
    };
    let kind = if wide { "f32" } else { "f64" };
    Ok(Some(format!(
        "R\t{kind}\t{number}\t{case}\t{}\t{}\t{status}\t{detail}\n",
        hex(&args),
        hex(&out)
    )))
}
fn main() -> ExitCode {
    let params = params();
    let (mut text, mut count, mut failures) = (String::new(), 0_usize, Vec::new());
    for (file, body, wide) in FILES {
        let mut lines = body.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
        for line in lines {
            match row(file, wide, &cols, line, &params) {
                Ok(Some(r)) => {
                    text.push_str(&r);
                    count += 1;
                }
                Ok(None) => {}
                Err(why) => failures.push(format!("{file}: {why}: {line:.80}")),
            }
        }
    }
    let _ = writeln!(text, "END {count}");
    if params.len() != FUNCTION_NAMES.len() {
        failures.push("the table of argument names has the wrong length".to_string());
    }
    if !failures.is_empty() {
        let mut err = std::io::stderr();
        for why in failures.iter().take(20) {
            let _ = writeln!(err, "fixture_results: {why}");
        }
        let _ = writeln!(err, "fixture_results: {} failed rows", failures.len());
        return ExitCode::FAILURE;
    }
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
