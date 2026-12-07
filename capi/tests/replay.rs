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
                let mut det = filled(); let dp = Cell::<*mut RmDiamondErrorDetail>::new(&raw mut det);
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
                let want = result.as_ref().err().map_or(0, |err| expected(err, positions)); if result.is_err() { cr.fill(marker); cz.fill(Complex::new(marker, marker)); cb.fill(marker); }
                let mut ok = code == want && same(&out, &zout, &bout, (&cr, &cz, cb), marker) && detail_ok(&det, &result, code, err, name);
                if result.is_err() { // again, with fresh outputs and a null detail
                    (out.fill(marker), zout.fill(RmDiamondComplex { re: marker, im: marker }), bout.fill(RmDiamondBounds { lower: marker, upper: marker })); dp.set(null_mut());
                    ok &= call!().1 == code && same(&out, &zout, &bout, (&cr, &cz, cb), marker); }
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

// Declared functions with no fixture row: compare each C export with the core bit for bit, and
// check the encoded error (kind 1 plus the zero-based position of the named argument).
// Core oracle checks stay in tests/; these inputs are structural, not fixture values.
mod direct {
    use super::*;
    fn z(re: f64, im: f64) -> RmDiamondComplex<f64> {
        RmDiamondComplex { re, im }
    }
    fn zc(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }
    /// Unnormalised Choi matrix of the identity qubit channel (4 x 4, row-major).
    fn choi_id() -> ([RmDiamondComplex<f64>; 16], [Complex<f64>; 16]) {
        let mut a = [z(0.0, 0.0); 16];
        let mut b = [zc(0.0, 0.0); 16];
        for k in [0, 3, 12, 15] {
            a[k] = z(1.0, 0.0);
            b[k] = zc(1.0, 0.0);
        }
        (a, b)
    }
    fn state(p: f64) -> ([RmDiamondComplex<f64>; 4], [Complex<f64>; 4]) {
        (
            [z(p, 0.0), z(0.0, 0.0), z(0.0, 0.0), z(1.0 - p, 0.0)],
            [zc(p, 0.0), zc(0.0, 0.0), zc(0.0, 0.0), zc(1.0 - p, 0.0)],
        )
    }
    fn pos(code: i32, argument: i32) -> bool {
        code == 1 + 256 * (argument + 1) && c::rm_diamond_error_kind(code) == 1
    }
    fn dt() -> *mut RmDiamondErrorDetail {
        null_mut()
    }
    #[test]
    fn scalar_functions_match_core() {
        let (c1, r1) = state(1.0);
        let (c2, r2) = state(0.5);
        let mut o = 0.0_f64;
        // state_fidelity (d, rho, sigma)
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_state_fidelity(2, c1.as_ptr(), 4, c2.as_ptr(), 4, &raw mut o, dt())
        };
        let want = ricemath_diamond::norms::state_fidelity(2, &r1, &r2).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_state_fidelity(2, c1.as_ptr(), 3, c2.as_ptr(), 4, &raw mut o, dt())
        };
        assert!(pos(k, 1), "state_fidelity rho length: {k}");
        // schatten_norm (d, a, p)
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_schatten_norm(2, c2.as_ptr(), 4, 2.0, &raw mut o, dt()) };
        let want = ricemath_diamond::norms::schatten_norm(2, &r2, 2.0).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_schatten_norm(2, c2.as_ptr(), 4, 0.5, &raw mut o, dt()) };
        assert!(pos(k, 3), "schatten_norm p: {k}");
    }
    #[test]
    fn transfer_functions_match_core() {
        let (cj, rj) = choi_id();
        let mut o = 0.0_f64;
        // process_fidelity, unitarity, pauli_transfer_matrix on the identity Choi matrix
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_process_fidelity(2, cj.as_ptr(), 16, &raw mut o, dt()) };
        let want = ricemath_diamond::twirl::process_fidelity(2, &rj).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_process_fidelity(2, cj.as_ptr(), 15, &raw mut o, dt()) };
        assert!(pos(k, 1), "process_fidelity j length: {k}");
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_unitarity(1, cj.as_ptr(), 16, &raw mut o, dt()) };
        let want = ricemath_diamond::twirl::unitarity(1, &rj).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_unitarity(3, cj.as_ptr(), 16, &raw mut o, dt()) };
        assert!(pos(k, 0), "unitarity n: {k}");
        let mut m = [0.0_f64; 16];
        let mut wm = [0.0_f64; 16];
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_pauli_transfer_matrix(1, cj.as_ptr(), 16, m.as_mut_ptr(), 16, dt())
        };
        let want = ricemath_diamond::twirl::pauli_transfer_matrix(1, &rj, &mut wm).map_err(|_| ());
        assert!(k == 0 && want.is_ok() && m.map(f64::to_bits) == wm.map(f64::to_bits));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_pauli_transfer_matrix(3, cj.as_ptr(), 16, m.as_mut_ptr(), 16, dt())
        };
        assert!(pos(k, 0), "pauli_transfer_matrix n: {k}");
    }
    #[test]
    fn discrimination_functions_match_core() {
        let ph = [0.0_f64, 0.5, 1.0];
        let mut o = 0.0_f64;
        // dephasing_diamond (d, p, q) and depolarizing_discrimination (prior, d, p, q)
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_dephasing_diamond(2, 0.25, 0.75, &raw mut o, dt()) };
        let want = ricemath_diamond::pauli::dephasing_diamond(2, 0.25, 0.75).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_dephasing_diamond(2, f64::NAN, 0.75, &raw mut o, dt()) };
        assert!(pos(k, 1), "dephasing p: {k}");
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_depolarizing_discrimination(0.5, 2, 0.25, 0.75, &raw mut o, dt())
        };
        let want = ricemath_diamond::discrim::depolarizing_discrimination(0.5, 2, 0.25, 0.75)
            .map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_depolarizing_discrimination(2.0, 2, 0.25, 0.75, &raw mut o, dt())
        };
        assert!(pos(k, 0), "depolarizing_discrimination prior: {k}");
        // phase-based copies functions
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_unitary_diamond_copies_from_phases(ph.as_ptr(), 3, 2, &raw mut o, dt())
        };
        let want =
            ricemath_diamond::discrim::unitary_diamond_copies_from_phases(&ph, 2).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_unitary_diamond_copies_from_phases(ph.as_ptr(), 3, 0, &raw mut o, dt())
        };
        assert!(
            k != 0 && c::rm_diamond_error_kind(k) == 1,
            "copies zero: {k}"
        );
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_unitary_discrimination_copies_from_phases(
                0.5,
                ph.as_ptr(),
                3,
                2,
                &raw mut o,
                dt(),
            )
        };
        let want =
            ricemath_diamond::discrim::unitary_discrimination_copies_from_phases(0.5, &ph, 2)
                .map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_unitary_discrimination_copies_from_phases(
                -1.0,
                ph.as_ptr(),
                3,
                2,
                &raw mut o,
                dt(),
            )
        };
        assert!(pos(k, 0), "unitary_discrimination_copies prior: {k}");
        let mut n = 0_u32;
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_copies_for_perfect_discrimination(ph.as_ptr(), 3, &raw mut n, dt())
        };
        let want =
            ricemath_diamond::discrim::copies_for_perfect_discrimination(&ph).map_err(|_| ());
        assert!(k == 0 && want == Ok(n));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_copies_for_perfect_discrimination(core::ptr::null(), 3, &raw mut n, dt())
        };
        assert!(
            k != 0 && c::rm_diamond_error_kind(k) != 0,
            "null phases: {k}"
        );
    }
    #[test]
    fn vector_functions_match_core() {
        let p = [0.5_f64, 0.25, 0.125, 0.125];
        let q = [0.25_f64, 0.25, 0.25, 0.25];
        let mut o = 0.0_f64;
        // weyl_channel_diamond (d, p, q)
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_weyl_channel_diamond(2, p.as_ptr(), 4, q.as_ptr(), 4, &raw mut o, dt())
        };
        let want = ricemath_diamond::pauli::weyl_channel_diamond(2, &p, &q).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_weyl_channel_diamond(2, p.as_ptr(), 3, q.as_ptr(), 4, &raw mut o, dt())
        };
        assert!(
            k != 0 && c::rm_diamond_error_kind(k) == 1,
            "weyl p length: {k}"
        );
    }
    #[test]
    fn weyl_choi_and_pauli_discrimination_match_core() {
        let p = [0.5_f64, 0.25, 0.125, 0.125];
        let q = [0.25_f64, 0.25, 0.25, 0.25];
        let mut o = 0.0_f64;
        // weyl_channel_choi (d, p, out)
        let mut co = [z(0.0, 0.0); 16];
        let mut wo = [zc(0.0, 0.0); 16];
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k =
            unsafe { c::rm_diamond_weyl_channel_choi(2, p.as_ptr(), 4, co.as_mut_ptr(), 16, dt()) };
        let want = ricemath_diamond::pauli::weyl_channel_choi(2, &p, &mut wo).map_err(|_| ());
        let back: Vec<_> = co.iter().map(c::complex).collect();
        assert!(k == 0 && want.is_ok() && bits(&[], &back, [0.0; 2]) == bits(&[], &wo, [0.0; 2]));
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k =
            unsafe { c::rm_diamond_weyl_channel_choi(2, p.as_ptr(), 4, co.as_mut_ptr(), 15, dt()) };
        assert!(
            k != 0 && c::rm_diamond_error_kind(k) == 1,
            "weyl choi out length: {k}"
        );
        // pauli_channel_discrimination (prior, n, p, q)
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_pauli_channel_discrimination(
                0.5,
                1,
                p.as_ptr(),
                4,
                q.as_ptr(),
                4,
                &raw mut o,
                dt(),
            )
        };
        let want =
            ricemath_diamond::discrim::pauli_channel_discrimination(0.5, 1, &p, &q).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_pauli_channel_discrimination(
                0.5,
                9,
                p.as_ptr(),
                4,
                q.as_ptr(),
                4,
                &raw mut o,
                dt(),
            )
        };
        assert!(pos(k, 1), "pauli_channel_discrimination n: {k}");
        // qubit_ptm_discrimination (prior, a, b)
        let a = [0.5_f64, 0.5, 0.5];
        let b = [0.25_f64, 0.25, 0.25];
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_qubit_ptm_discrimination(
                0.5,
                a.as_ptr(),
                3,
                b.as_ptr(),
                3,
                &raw mut o,
                dt(),
            )
        };
        let want = ricemath_diamond::discrim::qubit_ptm_discrimination(0.5, &a, &b).map_err(|_| ());
        assert!(k == 0 && want.map(f64::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_qubit_ptm_discrimination(
                f64::NAN,
                a.as_ptr(),
                3,
                b.as_ptr(),
                3,
                &raw mut o,
                dt(),
            )
        };
        assert!(pos(k, 0), "qubit_ptm_discrimination prior: {k}");
    }
    #[test]
    fn f32_variant_matches_core() {
        let ph = [0.0_f32, 0.5, 1.0];
        let mut o = 0.0_f32;
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe {
            c::rm_diamond_unitary_diamond_copies_from_phases_f32(
                ph.as_ptr(),
                3,
                2,
                &raw mut o,
                dt(),
            )
        };
        let want =
            ricemath_diamond::discrim::unitary_diamond_copies_from_phases(&ph, 2).map_err(|_| ());
        assert!(k == 0 && want.map(f32::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_dephasing_diamond_f32(2, 0.25, 0.75, &raw mut o, dt()) };
        let want = ricemath_diamond::pauli::dephasing_diamond(2, 0.25_f32, 0.75).map_err(|_| ());
        assert!(k == 0 && want.map(f32::to_bits) == Ok(o.to_bits()));
        // SAFETY: every pointer is valid for its stated length, or null on purpose; `detail` is null.
        let k = unsafe { c::rm_diamond_dephasing_diamond_f32(2, f32::NAN, 0.75, &raw mut o, dt()) };
        assert!(pos(k, 1), "dephasing_f32 p: {k}");
    }
    /// Returns a C complex `f32` with real part `re`.
    fn z32(re: f32) -> RmDiamondComplex<f32> {
        RmDiamondComplex { re, im: 0.0 }
    }
    /// Returns a core complex `f32` with real part `re`.
    fn c32(re: f32) -> Complex<f32> {
        Complex::new(re, 0.0_f32)
    }
    /// Returns true when the call succeeded and `o` has the bits of `want`.
    fn eq(k: i32, want: Result<f32, Error>, o: f32) -> bool {
        k == 0 && want.map(f32::to_bits).ok() == Some(o.to_bits())
    }
    /// Returns the C and core forms of the identity-channel Choi matrix of one qubit.
    fn choi32() -> ([RmDiamondComplex<f32>; 16], [Complex<f32>; 16]) {
        let mut cj = [z32(0.0); 16];
        let mut rj = [c32(0.0); 16];
        for k in [0, 3, 12, 15] {
            cj[k] = z32(1.0);
            rj[k] = c32(1.0);
        }
        (cj, rj)
    }
    /// D5.1: the `_f32` state fidelity and Schatten norm equal the core bit for bit.
    #[test]
    fn remaining_f32_state_functions_match_core() {
        let mut o = 0.0_f32;
        let st = |p: f32| {
            (
                [z32(p), z32(0.0), z32(0.0), z32(1.0 - p)],
                [c32(p), c32(0.0), c32(0.0), c32(1.0 - p)],
            )
        };
        let (s1, r1) = st(1.0);
        let (s2, r2) = st(0.5);
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k = unsafe {
            c::rm_diamond_state_fidelity_f32(
                2,
                s1.as_ptr(),
                4,
                s2.as_ptr(),
                4,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(
            eq(k, ricemath_diamond::norms::state_fidelity(2, &r1, &r2), o),
            "state_fidelity_f32"
        );
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_schatten_norm_f32(2, s2.as_ptr(), 4, 2.0, &raw mut o, null_mut())
        };
        assert!(
            eq(k, ricemath_diamond::norms::schatten_norm(2, &r2, 2.0), o),
            "schatten_norm_f32"
        );
    }
    /// D5.1: the `_f32` process fidelity, unitarity and Pauli transfer matrix equal the core bit for bit.
    #[test]
    fn remaining_f32_channel_functions_match_core() {
        let mut o = 0.0_f32;
        let (cj, rj) = choi32();
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k = unsafe {
            c::rm_diamond_process_fidelity_f32(2, cj.as_ptr(), 16, &raw mut o, null_mut())
        };
        assert!(
            eq(k, ricemath_diamond::twirl::process_fidelity(2, &rj), o),
            "process_fidelity_f32"
        );
        // SAFETY: as above.
        let k = unsafe { c::rm_diamond_unitarity_f32(1, cj.as_ptr(), 16, &raw mut o, null_mut()) };
        assert!(
            eq(k, ricemath_diamond::twirl::unitarity(1, &rj), o),
            "unitarity_f32"
        );
        let (mut m, mut wm) = ([0.0_f32; 16], [0.0_f32; 16]);
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_pauli_transfer_matrix_f32(
                1,
                cj.as_ptr(),
                16,
                m.as_mut_ptr(),
                16,
                null_mut(),
            )
        };
        let want = ricemath_diamond::twirl::pauli_transfer_matrix(1, &rj, &mut wm);
        assert!(
            k == 0 && want.is_ok() && m.map(f32::to_bits) == wm.map(f32::to_bits),
            "pauli_transfer_matrix_f32"
        );
    }
    /// D5.1: the `_f32` discrimination and copy functions equal the core bit for bit.
    #[test]
    fn remaining_f32_discrimination_functions_match_core() {
        let mut o = 0.0_f32;
        let ph = [0.0_f32, 0.5, 1.0];
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k = unsafe {
            c::rm_diamond_depolarizing_discrimination_f32(
                0.5,
                2,
                0.25,
                0.75,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(
            eq(
                k,
                ricemath_diamond::discrim::depolarizing_discrimination(0.5, 2, 0.25, 0.75),
                o
            ),
            "depolarizing_discrimination_f32"
        );
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_unitary_discrimination_copies_from_phases_f32(
                0.5,
                ph.as_ptr(),
                3,
                2,
                &raw mut o,
                null_mut(),
            )
        };
        let want =
            ricemath_diamond::discrim::unitary_discrimination_copies_from_phases(0.5, &ph, 2);
        assert!(
            eq(k, want, o),
            "unitary_discrimination_copies_from_phases_f32"
        );
        let mut n = 0_u32;
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_copies_for_perfect_discrimination_f32(
                ph.as_ptr(),
                3,
                &raw mut n,
                null_mut(),
            )
        };
        assert!(
            k == 0
                && ricemath_diamond::discrim::copies_for_perfect_discrimination(&ph).ok()
                    == Some(n),
            "copies_f32"
        );
    }
    /// D5.1: the `_f32` Weyl and Pauli channel functions equal the core bit for bit.
    #[test]
    fn remaining_f32_weyl_functions_match_core() {
        let mut o = 0.0_f32;
        let p = [0.5_f32, 0.25, 0.125, 0.125];
        let q = [0.25_f32; 4];
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k = unsafe {
            c::rm_diamond_weyl_channel_diamond_f32(
                2,
                p.as_ptr(),
                4,
                q.as_ptr(),
                4,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(
            eq(
                k,
                ricemath_diamond::pauli::weyl_channel_diamond(2, &p, &q),
                o
            ),
            "weyl_channel_diamond_f32"
        );
        let (mut co, mut wo) = ([z32(0.0); 16], [c32(0.0); 16]);
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_weyl_channel_choi_f32(2, p.as_ptr(), 4, co.as_mut_ptr(), 16, null_mut())
        };
        let want = ricemath_diamond::pauli::weyl_channel_choi(2, &p, &mut wo);
        let back: Vec<_> = co.iter().map(c::complex).collect();
        assert!(
            k == 0 && want.is_ok() && bits(&[], &back, [0.0; 2]) == bits(&[], &wo, [0.0; 2]),
            "weyl_channel_choi_f32"
        );
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_pauli_channel_discrimination_f32(
                0.5,
                1,
                p.as_ptr(),
                4,
                q.as_ptr(),
                4,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(
            eq(
                k,
                ricemath_diamond::discrim::pauli_channel_discrimination(0.5, 1, &p, &q),
                o
            ),
            "pauli_channel_discrimination_f32"
        );
    }
    /// D5.1: the `_f32` qubit PTM discrimination equals the core bit for bit and checks its prior.
    #[test]
    fn remaining_f32_qubit_ptm_matches_core() {
        let mut o = 0.0_f32;
        let (a, b) = ([0.5_f32; 3], [0.25_f32; 3]);
        // SAFETY: every pointer is valid for its stated length; `detail` is null.
        let k = unsafe {
            c::rm_diamond_qubit_ptm_discrimination_f32(
                0.5,
                a.as_ptr(),
                3,
                b.as_ptr(),
                3,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(
            eq(
                k,
                ricemath_diamond::discrim::qubit_ptm_discrimination(0.5, &a, &b),
                o
            ),
            "qubit_ptm_discrimination_f32"
        );
        // SAFETY: as above.
        let k = unsafe {
            c::rm_diamond_qubit_ptm_discrimination_f32(
                f32::NAN,
                a.as_ptr(),
                3,
                b.as_ptr(),
                3,
                &raw mut o,
                null_mut(),
            )
        };
        assert!(pos(k, 0), "qubit_ptm_discrimination_f32 prior: {k}");
    }
}

/// D5.2: the helpers answer for every kind, every position and out-of-range codes.
#[test]
fn helpers_are_infallible() {
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    let text = |p: *const c_char| {
        assert!(!p.is_null());
        // SAFETY: the helpers return static nul-terminated strings.
        unsafe { core::ffi::CStr::from_ptr(p) }
            .to_string_lossy()
            .into_owned()
    };
    for (kind, name) in (0_i32..).zip(names) {
        for position in 0..=16 {
            let code = kind + 256 * position;
            assert_eq!(c::rm_diamond_error_kind(code), kind, "{code}");
            assert_eq!(text(c::rm_diamond_error_kind_name(code)), name, "{code}");
        }
    }
    for code in [6, 99, 255, -1, i32::MIN, i32::MAX] {
        let _ = c::rm_diamond_error_kind(code);
        let name = text(c::rm_diamond_error_kind_name(code));
        assert!(
            names.contains(&name.as_str()) || name == "unknown",
            "{code}: {name}"
        );
    }
    assert_eq!(text(c::rm_diamond_version()), ricemath_diamond::VERSION);
}

/// D5.3: the first null argument is reported before any conversion or core check, outputs stay
/// untouched, and the detail holds that argument once; a null detail gives the same code.
macro_rules! null_order {
    ($test:ident, $t:ty, $f:path) => {
        #[test]
        fn $test() {
            let marker: $t = -12345.25;
            let j = [RmDiamondComplex::<$t> { re: 0.0, im: 0.0 }; 16];
            let nz: *const RmDiamondComplex<$t> = core::ptr::null();
            // (d_in, j1, j2, out) -> expected code and field; d_in 0 is invalid, so a null must win.
            let cases: [(usize, bool, bool, bool, i32, &str); 5] = [
                (0, false, false, false, 3 + 256 * 3, "j1"),
                (2, false, false, false, 3 + 256 * 3, "j1"),
                (0, true, false, false, 3 + 256 * 5, "j2"),
                (0, true, true, false, 3 + 256 * 7, "out"),
                (2, true, false, true, 3 + 256 * 5, "j2"),
            ];
            for (d, j1, j2, out, code, field) in cases {
                let mut b = [RmDiamondBounds::<$t> {
                    lower: marker,
                    upper: marker,
                }; 1];
                let ob = if out { b.as_mut_ptr() } else { null_mut() };
                for with_detail in [true, false] {
                    let mut det = filled();
                    let dp = if with_detail {
                        &raw mut det
                    } else {
                        null_mut()
                    };
                    // SAFETY: every non-null pointer is valid for its stated length; nulls are on purpose.
                    let k = unsafe {
                        $f(
                            d,
                            2,
                            if j1 { j.as_ptr() } else { nz },
                            16,
                            if j2 { j.as_ptr() } else { nz },
                            16,
                            ob,
                            dp,
                        )
                    };
                    assert_eq!(k, code, "{field} {d}");
                    assert_eq!(c::rm_diamond_error_kind(k), 3);
                    assert!(
                        b[0].lower.to_bits() == marker.to_bits()
                            && b[0].upper.to_bits() == marker.to_bits(),
                        "{field}: output written"
                    );
                    if with_detail {
                        assert_eq!(det.code, code);
                        assert_eq!(cstr(&det.field), field);
                        assert_eq!(cstr(&det.reason), "the pointer is null");
                        let mut again = det;
                        // SAFETY: as above; a second call writes the same detail, not an appended one.
                        let k2 = unsafe {
                            $f(
                                d,
                                2,
                                if j1 { j.as_ptr() } else { nz },
                                16,
                                if j2 { j.as_ptr() } else { nz },
                                16,
                                ob,
                                &raw mut again,
                            )
                        };
                        assert!(
                            k2 == k && again == det,
                            "{field}: detail differs on a second write"
                        );
                    }
                }
            }
        }
    };
}
null_order!(null_order_f64, f64, c::rm_diamond_diamond_distance_bounds);
null_order!(
    null_order_f32,
    f32,
    c::rm_diamond_diamond_distance_bounds_f32
);
