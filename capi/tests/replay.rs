//! Bitwise fixture replay through the exported C functions; oracle columns are unused.
#![cfg(test)]
use core::ffi::c_char;
use core::ptr::null_mut;
use ricemath_diamond::{Complex, Error, Float};
use ricemath_diamond_capi::{self as c, RmDiamondBounds, RmDiamondComplex, RmDiamondErrorDetail};

/// A detail struct full of other data: every byte is 0xA5.
fn filled() -> RmDiamondErrorDetail {
    let (w, q) = (u32::from_ne_bytes([0xA5; 4]), u64::from_ne_bytes([0xA5; 8]));
    RmDiamondErrorDetail {
        code: i32::from_ne_bytes([0xA5; 4]),
        set: w,
        expected: q,
        found: q,
        index: q,
        expected_value: f64::from_bits(q),
        found_value: f64::from_bits(q),
        field: [c_char::from_ne_bytes([0xA5]); 32],
        reason: [c_char::from_ne_bytes([0xA5]); 128],
    }
}
fn filled_zero() -> RmDiamondErrorDetail {
    RmDiamondErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
/// The C outputs equal the core outputs bit for bit, and the guard bounds entry is untouched.
fn same<T: Float>(
    out: &[T],
    zout: &[RmDiamondComplex<T>],
    bout: &[RmDiamondBounds<T>; 2],
    core: (&[T], &[Complex<T>], [T; 2]),
    marker: T,
) -> bool {
    let z: Vec<_> = zout.iter().map(c::complex).collect();
    bits(out, &z, [bout[0].lower, bout[0].upper]) == bits(core.0, core.1, core.2)
        && bits::<T>(&[], &[], [bout[1].lower, bout[1].upper]) == bits::<T>(&[], &[], [marker; 2])
}
/// All zero on success; else the fault of the core error, with the field of the fixture `error` column.
fn detail_ok(
    det: &RmDiamondErrorDetail,
    result: &Result<(), Error>,
    code: i32,
    err: &str,
    name: &str,
) -> bool {
    let Err(e) = result else {
        return *det == filled_zero();
    };
    let field = err.strip_prefix("InvalidInput:");
    *det == c::fault_of(e, &header_names(name)).detail()
        && det.code == code
        && field.is_none_or(|f| cstr(&det.field) == f && !cstr(&det.reason).is_empty())
}
fn cstr(a: &[c_char]) -> String {
    let bytes: Vec<u8> = a
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
/// The C argument names of a function in header order, without `detail`.
fn header_names(name: &str) -> Vec<&'static str> {
    let head = include_str!("../include/ricemath_diamond.h");
    let key = format!("int32_t rm_diamond_{name}(");
    let line = head
        .lines()
        .find(|l| l.starts_with(&key))
        .unwrap_or_default();
    let args = line
        .split_once('(')
        .map_or("", |(_, r)| r)
        .trim_end_matches(';')
        .trim_end_matches(')');
    let mut v: Vec<&str> = args
        .split(',')
        .filter_map(|a| a.trim().rsplit([' ', '*']).next())
        .collect();
    v.pop();
    v
}

// Expected counts and zero-based C parameter positions, transcribed from the header.
type Entry = (&'static str, usize, usize, &'static [(&'static str, i32)]);
#[rustfmt::skip]
const FUNCTIONS: &[Entry] = &[
    ("pauli_diagonal_diamond", 10, 4, &[("n", 0), ("c", 1)]),
    ("pauli_channel_diamond", 10, 4, &[("n", 0), ("p", 1), ("q", 3)]),
    ("qubit_ptm_diamond", 10, 2, &[("a", 0), ("b", 2)]),
    ("depolarizing_diamond", 12, 4, &[("d", 0), ("p", 1), ("q", 2)]),
    ("unitary_diamond_from_phases", 26, 4, &[("phases", 0)]),
    ("unitary_diamond_qubit", 14, 3, &[("u", 0), ("v", 2)]),
    ("unitary_discrimination_from_phases", 13, 3, &[("prior", 0), ("phases", 1)]),
    ("unitary_discrimination_qubit", 7, 2, &[("prior", 0), ("u", 1), ("v", 3)]),
    ("hermitian_eigenvalues", 16, 4, &[("d", 0), ("a", 1), ("values", 3)]),
    ("hermitian_eigen", 16, 4, &[("d", 0), ("a", 1), ("values", 3), ("vectors", 5)]),
    ("psd_sqrt", 10, 2, &[("d", 0), ("a", 1), ("out", 3)]),
    ("trace_norm", 13, 2, &[("d", 0), ("a", 1)]),
    ("operator_norm", 13, 2, &[("d", 0), ("a", 1)]),
    ("helstrom_success", 15, 4, &[("d", 0), ("prior", 1), ("rho", 2), ("sigma", 4)]),
    ("choi_from_kraus", 15, 6, &[("d_in", 0), ("d_out", 1), ("kraus", 2), ("out", 4)]),
    ("choi_of_unitary", 7, 2, &[("d", 0), ("u", 1), ("out", 3)]),
    ("choi_output_trace", 13, 3, &[("d_in", 0), ("d_out", 1), ("j", 2), ("out", 4)]),
    ("diamond_bounds", 19, 4, &[("d_in", 0), ("d_out", 1), ("j", 2)]),
    ("diamond_distance_bounds", 16, 5, &[("d_in", 0), ("d_out", 1), ("j1", 2), ("j2", 4)]),
    ("diamond_lower_at", 27, 5, &[("d_in", 0), ("d_out", 1), ("j", 2), ("sigma", 4)]),
    ("diamond_lower_product", 14, 3, &[("d_in", 0), ("d_out", 1), ("j", 2), ("ket", 4)]),
    ("pauli_twirl", 11, 4, &[("n", 0), ("j", 1), ("out", 3)]),
    ("average_gate_fidelity", 10, 3, &[("d", 0), ("j", 1)]),
];
fn numbers<T: core::str::FromStr>(s: &str) -> Result<Vec<T>, String> {
    if s == "-" {
        return Ok(Vec::new());
    }
    s.split(';')
        .map(|v| v.parse().map_err(|_| format!("bad number {v:?}")))
        .collect()
}
fn split<T>(a: &[T], k: usize) -> (&[T], &[T]) {
    a.split_at(k.min(a.len()))
}
fn cm<T: Float>(a: &[T]) -> Vec<Complex<T>> {
    a.chunks_exact(2)
        .map(|v| Complex::new(v[0], v[1]))
        .collect()
}
fn bits<T: Float>(r: &[T], z: &[Complex<T>], b: [T; 2]) -> Vec<u64> {
    r.iter()
        .copied()
        .chain(z.iter().flat_map(|v| [v.re, v.im]))
        .chain(b)
        .map(|v| v.to_f64().to_bits())
        .collect()
}
fn expected(error: &Error, positions: &[(&str, i32)]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => positions
            .iter()
            .find(|(n, _)| n == name)
            .map_or(1, |(_, p)| 1 + 256 * (p + 1)),
        Error::NoValue { .. } => 2,
        _ => 5,
    }
}
macro_rules! f64_call {
    ($a:path, $b:path) => {
        $a
    };
}
macro_rules! f32_call {
    ($a:path, $b:path) => {
        $b
    };
}
fn inputs<'a, T>(
    name: &str,
    d: usize,
    e: usize,
    input: &'a [T],
) -> Result<(&'a [T], &'a [T]), String> {
    let k = match name {
        "pauli_channel_diamond" => 4_usize
            .checked_pow(u32::try_from(d).map_err(|_| "bad n")?)
            .ok_or("n overflow")?,
        "qubit_ptm_diamond" => 3,
        "unitary_diamond_qubit" | "unitary_discrimination_qubit" => 8,
        "helstrom_success" => 2 * d * d,
        "diamond_distance_bounds" | "diamond_lower_at" | "diamond_lower_product" => {
            2 * (d * e).pow(2)
        }
        _ => input.len(),
    };
    Ok(split(input, k))
}
macro_rules! replay {
    ($test:ident, $t:ty, $pick:ident, $file:literal, $dollar:tt) => {
        mod $test {
        use super::{cm, detail_ok, expected, same, filled, inputs, numbers, split, c, Complex, Float, RmDiamondBounds, RmDiamondComplex, RmDiamondErrorDetail, FUNCTIONS, null_mut};
        use core::cell::Cell;
        fn check(name: &str, i: &[usize], a: &[$t], positions: &[(&str, i32)], err: &str) -> Result<(bool, bool, i32, i32), String> {
                let needed = if name.starts_with("diamond_") || matches!(name, "choi_from_kraus" | "choi_output_trace") { 2 } else if name.contains("from_phases") || name.contains("diamond_qubit") || name == "unitary_discrimination_qubit" || name == "qubit_ptm_diamond" { 0 } else { 1 };
                if i.len() != needed || i.iter().any(|v| *v > 64) || (name == "depolarizing_diamond" && a.len() != 2) || ((name.starts_with("unitary_discrimination") || name == "helstrom_success") && a.is_empty()) { return Err(format!("{name}: malformed arguments")); }
                let d = i.first().copied().unwrap_or(0);
                let e = i.get(1).copied().unwrap_or(0);
                let prior = a.first().copied().unwrap_or(0.0);
                let rest = split(a, 1).1;
                let input = if name.starts_with("unitary_discrimination") || name == "helstrom_success" { rest } else { a };
                let (p, q) = inputs(name, d, e, input)?;
                let (zp, zq) = (cm(p), cm(q));
                assert!(zp.len() <= 256 && zq.len() <= 256, "{name}: complex input limit");
                let cp: Vec<_> = zp.iter().map(c::complex_of).collect();
                let cq: Vec<_> = zq.iter().map(c::complex_of).collect();
                let rl = match name { "hermitian_eigenvalues" | "hermitian_eigen" => d.min(64), "pauli_twirl" => 16, _ => 1 };
                let cl = match name {
                    "hermitian_eigen" => d.min(64).pow(2),
                    "psd_sqrt" | "choi_output_trace" => d * d,
                    "choi_of_unitary" => d.pow(4), "choi_from_kraus" => (d * e).pow(2), _ => 0,
                };
                let marker: $t = -12345.25;
                let mut cr = vec![marker; rl + 2];
                let mut cz = vec![Complex::new(marker, marker); cl + 2];
                let mut cb = [marker; 2];
                let mut out = cr.clone();
                let mut zout = vec![RmDiamondComplex { re: marker, im: marker }; cl + 2];
                let mut bout = [RmDiamondBounds { lower: marker, upper: marker }; 2];
                let mut det = filled();
                let dp: Cell<*mut RmDiamondErrorDetail> = Cell::new(&raw mut det);
                macro_rules! core_out {
                    (scalar, $dollar f:path, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a),*).map(|v| cr[0] = v) };
                    (bounds, $dollar f:path, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a),*).map(|v| cb = [v.lower, v.upper]) };
                    (real, $dollar f:path, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* &mut cr[..rl]) };
                    (matrix, $dollar f:path, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* &mut cz[..cl]) };
                    (eigen, $dollar f:path, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* &mut cr[..rl], &mut cz[..cl]) };
                }
                macro_rules! c_out {
                    (scalar, $dollar f:expr, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* out.as_mut_ptr(), dp.get()) };
                    (bounds, $dollar f:expr, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* bout.as_mut_ptr(), dp.get()) };
                    (real, $dollar f:expr, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* out.as_mut_ptr(), rl, dp.get()) };
                    (matrix, $dollar f:expr, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* zout.as_mut_ptr(), cl, dp.get()) };
                    (eigen, $dollar f:expr, ($dollar ($dollar a:expr),*)) => { $dollar f($dollar ($dollar a,)* out.as_mut_ptr(), rl, zout.as_mut_ptr(), cl, dp.get()) };
                }
                macro_rules! row {
                    ($dollar kind:ident, $dollar core:path, $dollar c64:path, $dollar c32:path, $dollar ra:tt, $dollar ca:tt) => {{
                        let result = core_out!($dollar kind, $dollar core, $dollar ra);
                        // SAFETY: all inputs and outputs have separate, aligned storage of the stated lengths; empty vectors have non-null pointers.
                        let code = unsafe { c_out!($dollar kind, $pick!($dollar c64, $dollar c32), $dollar ca) };
                        (result, code)
                    }};
                }
                macro_rules! call { () => { match name {
                    "pauli_diagonal_diamond" => row!(scalar, ricemath_diamond::pauli_diagonal_diamond, c::rm_diamond_pauli_diagonal_diamond, c::rm_diamond_pauli_diagonal_diamond_f32, (d, a), (d, a.as_ptr(), a.len())),
                    "pauli_channel_diamond" => row!(scalar, ricemath_diamond::pauli_channel_diamond, c::rm_diamond_pauli_channel_diamond, c::rm_diamond_pauli_channel_diamond_f32, (d, p, q), (d, p.as_ptr(), p.len(), q.as_ptr(), q.len())),
                    "qubit_ptm_diamond" => row!(scalar, ricemath_diamond::qubit_ptm_diamond, c::rm_diamond_qubit_ptm_diamond, c::rm_diamond_qubit_ptm_diamond_f32, (p, q), (p.as_ptr(), p.len(), q.as_ptr(), q.len())),
                    "depolarizing_diamond" => row!(scalar, ricemath_diamond::depolarizing_diamond, c::rm_diamond_depolarizing_diamond, c::rm_diamond_depolarizing_diamond_f32, (d, a[0], a[1]), (d, a[0], a[1])),
                    "unitary_diamond_from_phases" => row!(scalar, ricemath_diamond::unitary_diamond_from_phases, c::rm_diamond_unitary_diamond_from_phases, c::rm_diamond_unitary_diamond_from_phases_f32, (a), (a.as_ptr(), a.len())),
                    "unitary_diamond_qubit" => row!(scalar, ricemath_diamond::unitary_diamond_qubit, c::rm_diamond_unitary_diamond_qubit, c::rm_diamond_unitary_diamond_qubit_f32, (&zp, &zq), (cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "unitary_discrimination_from_phases" => row!(scalar, ricemath_diamond::unitary_discrimination_from_phases, c::rm_diamond_unitary_discrimination_from_phases, c::rm_diamond_unitary_discrimination_from_phases_f32, (prior, rest), (prior, rest.as_ptr(), rest.len())),
                    "unitary_discrimination_qubit" => row!(scalar, ricemath_diamond::unitary_discrimination_qubit, c::rm_diamond_unitary_discrimination_qubit, c::rm_diamond_unitary_discrimination_qubit_f32, (prior, &zp, &zq), (prior, cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "hermitian_eigenvalues" => row!(real, ricemath_diamond::hermitian_eigenvalues, c::rm_diamond_hermitian_eigenvalues, c::rm_diamond_hermitian_eigenvalues_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "hermitian_eigen" => row!(eigen, ricemath_diamond::hermitian_eigen, c::rm_diamond_hermitian_eigen, c::rm_diamond_hermitian_eigen_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "psd_sqrt" => row!(matrix, ricemath_diamond::psd_sqrt, c::rm_diamond_psd_sqrt, c::rm_diamond_psd_sqrt_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "trace_norm" => row!(scalar, ricemath_diamond::trace_norm, c::rm_diamond_trace_norm, c::rm_diamond_trace_norm_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "operator_norm" => row!(scalar, ricemath_diamond::operator_norm, c::rm_diamond_operator_norm, c::rm_diamond_operator_norm_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "helstrom_success" => row!(scalar, ricemath_diamond::helstrom_success, c::rm_diamond_helstrom_success, c::rm_diamond_helstrom_success_f32, (d, prior, &zp, &zq), (d, prior, cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "choi_from_kraus" => row!(matrix, ricemath_diamond::choi_from_kraus, c::rm_diamond_choi_from_kraus, c::rm_diamond_choi_from_kraus_f32, (d, e, &zp), (d, e, cp.as_ptr(), cp.len())),
                    "choi_of_unitary" => row!(matrix, ricemath_diamond::choi_of_unitary, c::rm_diamond_choi_of_unitary, c::rm_diamond_choi_of_unitary_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "choi_output_trace" => row!(matrix, ricemath_diamond::choi_output_trace, c::rm_diamond_choi_output_trace, c::rm_diamond_choi_output_trace_f32, (d, e, &zp), (d, e, cp.as_ptr(), cp.len())),
                    "diamond_bounds" => row!(bounds, ricemath_diamond::diamond_bounds, c::rm_diamond_diamond_bounds, c::rm_diamond_diamond_bounds_f32, (d, e, &zp), (d, e, cp.as_ptr(), cp.len())),
                    "diamond_distance_bounds" => row!(bounds, ricemath_diamond::diamond_distance_bounds, c::rm_diamond_diamond_distance_bounds, c::rm_diamond_diamond_distance_bounds_f32, (d, e, &zp, &zq), (d, e, cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "diamond_lower_at" => row!(scalar, ricemath_diamond::diamond_lower_at, c::rm_diamond_diamond_lower_at, c::rm_diamond_diamond_lower_at_f32, (d, e, &zp, &zq), (d, e, cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "diamond_lower_product" => row!(scalar, ricemath_diamond::diamond_lower_product, c::rm_diamond_diamond_lower_product, c::rm_diamond_diamond_lower_product_f32, (d, e, &zp, &zq), (d, e, cp.as_ptr(), cp.len(), cq.as_ptr(), cq.len())),
                    "pauli_twirl" => row!(real, ricemath_diamond::pauli_twirl, c::rm_diamond_pauli_twirl, c::rm_diamond_pauli_twirl_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    "average_gate_fidelity" => row!(scalar, ricemath_diamond::average_gate_fidelity, c::rm_diamond_average_gate_fidelity, c::rm_diamond_average_gate_fidelity_f32, (d, &zp), (d, cp.as_ptr(), cp.len())),
                    _ => return Err(format!("missing dispatch {name}")),
                } } }
                let (result, code) = call!();
                let want = result.as_ref().err().map_or(0, |err| expected(err, positions));
                if result.is_err() { cr.fill(marker); cz.fill(Complex::new(marker, marker)); cb.fill(marker); }
                let mut ok = code == want && same(&out, &zout, &bout, (&cr, &cz, cb), marker);
                ok &= detail_ok(&det, &result, code, err, name);
                if result.is_err() {
                    // Same call again with fresh outputs and a null detail.
                    (out.fill(marker), zout.fill(RmDiamondComplex { re: marker, im: marker }), bout.fill(RmDiamondBounds { lower: marker, upper: marker }));
                    dp.set(null_mut());
                    ok &= call!().1 == code && same(&out, &zout, &bout, (&cr, &cz, cb), marker);
                }
                Ok((result.is_err(), ok, code, want))
        }
        #[test]
        fn replay() -> Result<(), String> {
            let mut lines = include_str!(concat!("../../tests/fixtures/", $file))
                .lines().filter(|l| !l.starts_with('#'));
            let header: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
            let mut cols = Vec::new();
            for name in ["function", "variant", "case", "ints", "args", "error"] {
                cols.push(header.iter().position(|h| *h == name).ok_or_else(|| format!("missing {name}"))?);
            }
            let mut counts = vec![(0, 0); FUNCTIONS.len()];
            let mut failures = Vec::new();
            for line in lines {
                let fields: Vec<_> = line.split('\t').collect();
                if fields.len() != header.len() { return Err(format!("{}: malformed row", $file)); }
                let name = fields[cols[0]];
                let Some(index) = FUNCTIONS.iter().position(|f| f.0 == name) else { continue; };
                let i = numbers::<usize>(fields[cols[3]])?;
                let a: Vec<$t> = numbers::<f64>(fields[cols[4]])?.into_iter().map(<$t>::from_f64).collect();
                let (is_error, matches, code, want) = check(name, &i, &a, FUNCTIONS[index].3, fields[cols[5]])?;
                counts[index].0 += 1;
                counts[index].1 += usize::from(is_error);
                if !matches || is_error != (fields[cols[5]] != "-") {
                    if failures.len() < 20 { failures.push(format!("{} {name} {} {}: code {code}, expected {want}; output/error mismatch", $file, fields[cols[1]], fields[cols[2]])); }
                }
            }
            for (f, got) in FUNCTIONS.iter().zip(&counts) {
                println!("{} {}: {} rows, {} error rows", $file, f.0, got.0, got.1);
                if *got != (f.1, f.2) && failures.len() < 20 { failures.push(format!("{} {}: counts {got:?}, expected {:?}", $file, f.0, (f.1, f.2))); }
            }
            let totals = counts.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
            println!("{}: {} rows, {} error rows", $file, totals.0, totals.1);
            if totals != (317, 79) && failures.len() < 20 { failures.push(format!("{}: totals {totals:?}", $file)); }
            if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
        }
        }
    };
}
replay!(replay_f64, f64, f64_call, "values.tsv", $);
replay!(replay_f32, f32, f32_call, "values_f32.tsv", $);
