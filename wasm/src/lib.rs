//! WebAssembly module with a plain C ABI: numbered calls over one argument list and one result list.
use core::cell::RefCell;
use core::cmp::Ordering;
use core::ffi::CStr;
use ricemath_diamond::{
    Complex, Error, Float, bounds, choi, discrim, eigen, norms, pauli, twirl, unitary, witness,
};
use ricemath_diamond_capi::{RmDiamondErrorDetail, fault_of};
/// Status of a call with a wrong argument count, an unknown function number or too many values.
pub const RM_DIAMOND_WASM_BAD_CALL: i32 = 100;
/// Most values in an argument list.
const MAX_VALUES: u32 = 16_777_216;
/// Names of the functions; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 37] = [
    c"pauli_diagonal_diamond", c"pauli_channel_diamond", c"qubit_ptm_diamond", c"depolarizing_diamond",
    c"unitary_diamond_from_phases", c"unitary_diamond_qubit", c"unitary_discrimination_from_phases",
    c"unitary_discrimination_qubit", c"hermitian_eigenvalues", c"hermitian_eigen", c"psd_sqrt", c"trace_norm",
    c"operator_norm", c"helstrom_success", c"choi_from_kraus", c"choi_of_unitary", c"choi_output_trace",
    c"diamond_bounds", c"diamond_distance_bounds", c"diamond_lower_at", c"diamond_lower_product", c"pauli_twirl",
    c"average_gate_fidelity", c"schatten_norm", c"state_fidelity", c"weyl_channel_diamond", c"dephasing_diamond",
    c"weyl_channel_choi", c"pauli_transfer_matrix", c"process_fidelity", c"unitarity",
    c"unitary_diamond_copies_from_phases", c"unitary_discrimination_copies_from_phases",
    c"copies_for_perfect_discrimination", c"pauli_channel_discrimination", c"depolarizing_discrimination",
    c"qubit_ptm_discrimination",
];
/// Names of the scalar arguments and slices of each function, in argument-list order (the position in an error code).
#[rustfmt::skip]
const PARAMS: [&str; 37] = [
    "n c", "n p q", "a b", "d p q", "phases", "u v", "prior phases", "prior u v", "d a", "d a", "d a", "d a", "d a",
    "d prior rho sigma", "d_in d_out kraus", "d u", "d_in d_out j", "d_in d_out j", "d_in d_out j1 j2",
    "d_in d_out j sigma", "d_in d_out j ket", "n j", "d j", "d p a", "d rho sigma", "d p q", "d p q", "d p", "n j",
    "d j", "n j", "copies phases", "prior copies phases", "phases", "prior n p q", "prior d p q", "prior a b",
];
/// A failed call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Wrong argument count, unknown function number or too many values.
    BadCall(&'static str),
    /// Error of the core function.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
/// Reader of the argument list: scalars first, then the slices; the last slice is the rest of the list.
struct Rd<'a>(&'a [f64]);
fn bad<E>(_: E) -> Fault {
    Fault::BadCall("not a count")
}
impl Rd<'_> {
    fn raw(&mut self) -> Result<f64, Fault> {
        let (head, tail) = self
            .0
            .split_first()
            .ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(*head)
    }
    /// A count: an integer-valued float up to `MAX_VALUES`, found by bisection (no float cast).
    fn size(&mut self) -> Result<usize, Fault> {
        let x = self.raw()?;
        let (mut lo, mut hi) = (0_u32, MAX_VALUES);
        while lo <= hi {
            let mid = lo + (hi - lo) / 2;
            match f64::from(mid).partial_cmp(&x) {
                Some(Ordering::Equal) => return usize::try_from(mid).map_err(bad),
                Some(Ordering::Less) => lo = mid + 1,
                _ if mid == 0 => break,
                _ => hi = mid - 1,
            }
        }
        Err(Fault::BadCall("not a count"))
    }
    fn count(&mut self) -> Result<u32, Fault> {
        u32::try_from(self.size()?).map_err(bad)
    }
    fn real<T: Float>(&mut self) -> Result<T, Fault> {
        Ok(T::from_f64(self.raw()?))
    }
    /// `n` floats per entry, `per` entries: a length prefix when `first`, else the rest of the list.
    fn take(&mut self, first: bool, per: usize) -> Result<&[f64], Fault> {
        let n = if first {
            self.size()?
                .checked_mul(per)
                .ok_or(Fault::BadCall("too long"))?
        } else {
            self.0.len()
        };
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(head)
    }
    fn reals<T: Float>(&mut self, first: bool) -> Result<Vec<T>, Fault> {
        Ok(self
            .take(first, 1)?
            .iter()
            .map(|x| T::from_f64(*x))
            .collect())
    }
    fn cplx<T: Float>(&mut self, first: bool) -> Result<Vec<Complex<T>>, Fault> {
        let s = self.take(first, 2)?;
        if s.len() % 2 != 0 {
            return Err(Fault::BadCall("odd number of values in a complex list"));
        }
        let pair = |c: &[f64]| match c {
            [re, im] => Complex::new(T::from_f64(*re), T::from_f64(*im)),
            _ => Complex::zero(),
        };
        Ok(s.chunks_exact(2).map(pair).collect())
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Fault::BadCall("too many arguments"))
        }
    }
}
fn sc<T: Float>(out: &mut Vec<f64>, v: Result<T, Error>) -> Result<(), Fault> {
    out.push(v?.to_f64());
    Ok(())
}
fn rl<T: Float>(out: &mut Vec<f64>, v: &[T]) {
    out.extend(v.iter().map(|x| x.to_f64()));
}
fn cx<T: Float>(out: &mut Vec<f64>, v: &[Complex<T>]) {
    out.extend(v.iter().flat_map(|c| [c.re.to_f64(), c.im.to_f64()]));
}
fn bd<T: Float>(
    out: &mut Vec<f64>,
    v: Result<ricemath_diamond::DiamondBounds<T>, Error>,
) -> Result<(), Fault> {
    let b = v?;
    rl(out, &[b.lower, b.upper]);
    Ok(())
}
/// Dimension clamped to the core limit, for the size of an output buffer; the core rejects a larger one first.
fn dim(d: usize) -> usize {
    d.min(ricemath_diamond::MAX_DIM)
}
/// Calls function number `function` of the core with `args`; the results go to `out`.
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or a list above 16777216 values;
/// [`Fault::Core`] for an error of the core function. `out` is empty after an error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let ok = if args.len() > usize::try_from(MAX_VALUES).map_err(bad)? {
        Err(Fault::BadCall("too many values"))
    } else {
        dispatch::<T>(function, &mut Rd(args), out)
    };
    if ok.is_err() {
        out.clear();
    }
    ok
}
fn dispatch<T: Float>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0..=12 => part1::<T>(function, r, out),
        13..=24 => part2::<T>(function, r, out),
        25..=36 => part3::<T>(function, r, out),
        _ => Err(Fault::BadCall("unknown function number")),
    }
}
#[rustfmt::skip]
fn part1<T: Float>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let zero = Complex::<T>::zero();
    match function {
        0 => { let n = r.size()?; let c = r.reals::<T>(false)?; sc(out, pauli::pauli_diagonal_diamond(n, &c)) }
        1 => { let n = r.size()?; let p = r.reals::<T>(true)?; let q = r.reals::<T>(false)?; sc(out, pauli::pauli_channel_diamond(n, &p, &q)) }
        2 => { let a = r.reals::<T>(true)?; let b = r.reals::<T>(false)?; sc(out, pauli::qubit_ptm_diamond(&a, &b)) }
        3 => { let d = r.size()?; let (p, q) = (r.real::<T>()?, r.real::<T>()?); r.end()?; sc(out, pauli::depolarizing_diamond(d, p, q)) }
        4 => { let p = r.reals::<T>(false)?; sc(out, unitary::unitary_diamond_from_phases(&p)) }
        5 => { let u = r.cplx::<T>(true)?; let v = r.cplx::<T>(false)?; sc(out, unitary::unitary_diamond_qubit(&u, &v)) }
        6 => { let w = r.real::<T>()?; let p = r.reals::<T>(false)?; sc(out, discrim::unitary_discrimination_from_phases(w, &p)) }
        7 => { let w = r.real::<T>()?; let u = r.cplx::<T>(true)?; let v = r.cplx::<T>(false)?; sc(out, discrim::unitary_discrimination_qubit(w, &u, &v)) }
        8 => { let d = r.size()?; let a = r.cplx::<T>(false)?; let mut v = vec![T::ZERO; dim(d)]; eigen::hermitian_eigenvalues(d, &a, &mut v)?; rl(out, &v); Ok(()) }
        9 => { let d = r.size()?; let a = r.cplx::<T>(false)?; let mut v = vec![T::ZERO; dim(d)]; let mut w = vec![zero; dim(d).pow(2)];
               eigen::hermitian_eigen(d, &a, &mut v, &mut w)?; rl(out, &v); cx(out, &w); Ok(()) }
        10 => { let d = r.size()?; let a = r.cplx::<T>(false)?; let mut w = vec![zero; dim(d).pow(2)]; eigen::psd_sqrt(d, &a, &mut w)?; cx(out, &w); Ok(()) }
        11 => { let d = r.size()?; let a = r.cplx::<T>(false)?; sc(out, norms::trace_norm(d, &a)) }
        12 => { let d = r.size()?; let a = r.cplx::<T>(false)?; sc(out, norms::operator_norm(d, &a)) }
        _ => Err(Fault::BadCall("unknown function number")),
    }
}
#[rustfmt::skip]
fn part2<T: Float>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let zero = Complex::<T>::zero();
    match function {
        13 => { let d = r.size()?; let w = r.real::<T>()?; let s =r.cplx::<T>(true)?; let t = r.cplx::<T>(false)?; sc(out, norms::helstrom_success(d, w, &s, &t)) }
        14 => { let (i, o) = (r.size()?, r.size()?); let k = r.cplx::<T>(false)?; let mut w = vec![zero; (dim(i) * dim(o)).pow(2)];
                choi::choi_from_kraus(i, o, &k, &mut w)?; cx(out, &w); Ok(()) }
        15 => { let d = r.size()?; let u = r.cplx::<T>(false)?; let mut w = vec![zero; dim(d).pow(4)]; choi::choi_of_unitary(d, &u, &mut w)?; cx(out, &w); Ok(()) }
        16 => { let (i, o) = (r.size()?, r.size()?); let j = r.cplx::<T>(false)?; let mut w = vec![zero; dim(i).pow(2)];
                choi::choi_output_trace(i, o, &j, &mut w)?; cx(out, &w); Ok(()) }
        17 => { let (i, o) = (r.size()?, r.size()?); let j = r.cplx::<T>(false)?; bd(out, bounds::diamond_bounds(i, o, &j)) }
        18 => { let (i, o) = (r.size()?, r.size()?); let j = r.cplx::<T>(true)?; let k = r.cplx::<T>(false)?; bd(out, bounds::diamond_distance_bounds(i, o, &j, &k)) }
        19 => { let (i, o) = (r.size()?, r.size()?); let j = r.cplx::<T>(true)?; let s = r.cplx::<T>(false)?; sc(out, witness::diamond_lower_at(i, o, &j, &s)) }
        20 => { let (i, o) = (r.size()?, r.size()?); let j = r.cplx::<T>(true)?; let k = r.cplx::<T>(false)?; sc(out, witness::diamond_lower_product(i, o, &j, &k)) }
        21 => { let n = r.size()?; let j = r.cplx::<T>(false)?; let mut w = vec![T::ZERO; 1 << (2 * n.min(2))]; twirl::pauli_twirl(n, &j, &mut w)?; rl(out, &w); Ok(()) }
        22 => { let d = r.size()?; let j = r.cplx::<T>(false)?; sc(out, twirl::average_gate_fidelity(d, &j)) }
        23 => { let d = r.size()?; let p = r.real::<T>()?; let a = r.cplx::<T>(false)?; sc(out, norms::schatten_norm(d, &a, p)) }
        24 => { let d = r.size()?; let s = r.cplx::<T>(true)?; let t = r.cplx::<T>(false)?; sc(out, norms::state_fidelity(d, &s, &t)) }
        _ => Err(Fault::BadCall("unknown function number")),
    }
}
#[rustfmt::skip]
fn part3<T: Float>(function: u32, r: &mut Rd<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let zero = Complex::<T>::zero();
    match function {
        25 => { let d = r.size()?; let p = r.reals::<T>(true)?; let q = r.reals::<T>(false)?; sc(out, pauli::weyl_channel_diamond(d, &p, &q)) }
        26 => { let d = r.size()?; let (p, q) = (r.real::<T>()?, r.real::<T>()?); r.end()?; sc(out, pauli::dephasing_diamond(d, p, q)) }
        27 => { let d = r.size()?; let p = r.reals::<T>(false)?; let mut w = vec![zero; dim(d).pow(4)]; pauli::weyl_channel_choi(d, &p, &mut w)?; cx(out, &w); Ok(()) }
        28 => { let n = r.size()?; let j = r.cplx::<T>(false)?; let mut w = vec![T::ZERO; 1 << (4 * n.min(2))]; twirl::pauli_transfer_matrix(n, &j, &mut w)?; rl(out, &w); Ok(()) }
        29 => { let d = r.size()?; let j = r.cplx::<T>(false)?; sc(out, twirl::process_fidelity(d, &j)) }
        30 => { let n = r.size()?; let j = r.cplx::<T>(false)?; sc(out, twirl::unitarity(n, &j)) }
        31 => { let c = r.count()?; let p = r.reals::<T>(false)?; sc(out, discrim::unitary_diamond_copies_from_phases(&p, c)) }
        32 => { let w = r.real::<T>()?; let c = r.count()?; let p = r.reals::<T>(false)?; sc(out, discrim::unitary_discrimination_copies_from_phases(w, &p, c)) }
        33 => { let p = r.reals::<T>(false)?; out.push(f64::from(discrim::copies_for_perfect_discrimination(&p)?)); Ok(()) }
        34 => { let w = r.real::<T>()?; let n = r.size()?; let p = r.reals::<T>(true)?; let q = r.reals::<T>(false)?; sc(out, discrim::pauli_channel_discrimination(w, n, &p, &q)) }
        35 => { let w = r.real::<T>()?; let d = r.size()?; let (p, q) = (r.real::<T>()?, r.real::<T>()?); r.end()?; sc(out, discrim::depolarizing_discrimination(w, d, p, q)) }
        36 => { let w = r.real::<T>()?; let a = r.reals::<T>(true)?; let b = r.reals::<T>(false)?; sc(out, discrim::qubit_ptm_discrimination(w, &a, &b)) }
        _ => Err(Fault::BadCall("unknown function number")),
    }
}
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmDiamondErrorDetail,
}
fn zero_detail() -> RmDiamondErrorDetail {
    let mut d = fault_of(&Error::NoValue { reason: "" }, &[]).detail();
    d.code = 0;
    d
}
std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: zero_detail() });
}
fn address<P>(p: *const P) -> u32 {
    u32::try_from(p as usize).unwrap_or(0)
}
/// Runs one call on the stored argument list; returns the status.
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let args = core::mem::take(&mut st.args);
        let mut out = core::mem::take(&mut st.result);
        let res = call::<T>(function, &args, &mut out);
        st.args = args;
        st.result = out;
        st.detail = zero_detail();
        match res {
            Ok(()) => 0,
            Err(Fault::BadCall(_)) => {
                st.detail.code = RM_DIAMOND_WASM_BAD_CALL;
                RM_DIAMOND_WASM_BAD_CALL
            }
            Err(Fault::Core(e)) => {
                let names: Vec<&str> = usize::try_from(function)
                    .ok()
                    .and_then(|i| PARAMS.get(i))
                    .map_or_else(Vec::new, |p| p.split_whitespace().collect());
                st.detail = fault_of(&e, &names).detail();
                st.detail.code
            }
        }
    })
}
/// Sets the length of the argument list to `count` values and returns its address; 0 above 16777216.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.args.clear();
        match usize::try_from(count) {
            Ok(n) if count <= MAX_VALUES => {
                st.args.resize(n, 0.0);
                address(st.args.as_ptr())
            }
            _ => 0,
        }
    })
}
/// Calls a function with the f64 argument list; returns 0, the C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// As `rm_diamond_wasm_call`, with each float argument rounded to f32 and the core called in f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().result.as_ptr()))
}
/// Number of f64 values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}
/// Address of the error detail record (`RmDiamondErrorDetail` of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_error_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().detail))
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the nul-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}
/// Address of the nul-terminated name of a status (the low byte of the code selects the kind).
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_status_name(status: i32) -> u32 {
    let name = match status {
        RM_DIAMOND_WASM_BAD_CALL => c"bad_call",
        s => match s & 255 {
            0 => c"ok",
            1 => c"invalid_input",
            2 => c"no_value",
            3 => c"null_pointer",
            4 => c"panic",
            5 => c"unknown_error",
            _ => c"unknown_status",
        },
    };
    address(name.as_ptr())
}
/// Address of the nul-terminated crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_wasm_version() -> u32 {
    address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}
#[cfg(test)]
mod tests {
    use super::*;
    const I2: [f64; 8] = [1., 0., 0., 0., 0., 0., 1., 0.];
    const RHO: [f64; 8] = [0.5, 0., 0., 0., 0., 0., 0.5, 0.];
    const KET: [f64; 4] = [1., 0., 0., 0.];
    const V: [f64; 8] = [1., 0., 0., 0., 0., 0., 0., 1.];
    const P4: [f64; 4] = [0.75, 0.25, 0., 0.];
    const Q4: [f64; 4] = [0.5, 0.5, 0., 0.];
    const PH: [f64; 2] = [0.25, 0.5];
    fn flat(parts: &[&[f64]]) -> Vec<f64> {
        parts.iter().flat_map(|p| p.iter().copied()).collect()
    }
    /// Choi matrix of the identity qubit channel, 4 x 4, interleaved.
    fn choi_id() -> Vec<f64> {
        let mut j = vec![0.; 32];
        for k in [0, 3, 12, 15] {
            j[2 * k] = 1.;
        }
        j
    }
    fn cc<T: Float>(v: &[f64]) -> Vec<Complex<T>> {
        v.chunks(2)
            .map(|c| Complex::new(T::from_f64(c[0]), T::from_f64(c[1])))
            .collect()
    }
    fn rr<T: Float>(v: &[f64]) -> Vec<T> {
        v.iter().map(|x| T::from_f64(*x)).collect()
    }
    fn fl<T: Float>(v: &[T]) -> Vec<f64> {
        v.iter().map(|x| x.to_f64()).collect()
    }
    fn fc<T: Float>(v: &[Complex<T>]) -> Vec<f64> {
        v.iter()
            .flat_map(|c| [c.re.to_f64(), c.im.to_f64()])
            .collect()
    }
    fn b2<T: Float>(b: ricemath_diamond::DiamondBounds<T>) -> Vec<f64> {
        fl(&[b.lower, b.upper])
    }
    fn s1<T: Float>(r: Result<T, Error>) -> Vec<f64> {
        fl(&[r.unwrap()])
    }
    /// The argument list of function `i` for one valid call.
    #[rustfmt::skip]
    fn args(i: u32) -> Vec<f64> {
        let (j, k) = (choi_id(), 2.);
        match i {
            0 => flat(&[&[1.], &[1., 0.5, 0.5, 0.5]]), 1 => flat(&[&[1., 4.], &P4, &Q4]), 2 => flat(&[&[3.], &[1., 0.5, 0.5], &[1., 0.25, 0.25]]),
            3 => vec![2., 0.25, 0.5], 4 => PH.to_vec(), 5 => flat(&[&[4.], &I2, &V]), 6 => flat(&[&[0.5], &PH]), 7 => flat(&[&[0.5, 4.], &I2, &V]),
            8 | 10 | 11 | 12 => flat(&[&[k], &I2]), 9 => flat(&[&[k], &I2]), 13 => flat(&[&[k, 0.5, 4.], &RHO, &I2]),
            14 => flat(&[&[k, k], &I2]), 15 => flat(&[&[k], &I2]), 16 | 17 => flat(&[&[k, k], &j]), 18 => flat(&[&[k, k, 16.], &j, &j]),
            19 => flat(&[&[k, k, 16.], &j, &RHO]), 20 => flat(&[&[k, k, 16.], &j, &KET]), 21 => flat(&[&[1.], &j]), 22 | 29 => flat(&[&[k], &j]),
            23 => flat(&[&[k, 2.], &I2]), 24 => flat(&[&[k, 4.], &RHO, &RHO]), 25 => flat(&[&[k, 4.], &P4, &Q4]), 26 => vec![2., 0.25, 0.5],
            27 => flat(&[&[k], &P4]), 28 | 30 => flat(&[&[1.], &j]), 31 => flat(&[&[3.], &PH]), 32 => flat(&[&[0.5, 3.], &PH]), 33 => PH.to_vec(),
            34 => flat(&[&[0.5, 1., 4.], &P4, &Q4]), 35 => vec![0.5, 2., 0.25, 0.5], _ => flat(&[&[0.5, 3.], &[1., 0.5, 0.5], &[1., 0.25, 0.25]]),
        }
    }
    /// The bits of the core function called directly with the inputs of `args`.
    #[rustfmt::skip]
    fn core<T: Float>(i: u32) -> Vec<f64> {
        let (j, id, rho, v, ket) = (cc::<T>(&choi_id()), cc::<T>(&I2), cc::<T>(&RHO), cc::<T>(&V), cc::<T>(&KET));
        let (p, q, ph, t) = (rr::<T>(&P4), rr::<T>(&Q4), rr::<T>(&PH), |x: f64| T::from_f64(x));
        let (a, b) = (rr::<T>(&[1., 0.5, 0.5]), rr::<T>(&[1., 0.25, 0.25]));
        let (mut w, mut x) = (vec![Complex::<T>::zero(); 256], vec![T::ZERO; 256]);
        match i {
            0 => s1(pauli::pauli_diagonal_diamond(1, &rr::<T>(&[1., 0.5, 0.5, 0.5]))), 1 => s1(pauli::pauli_channel_diamond(1, &p, &q)),
            2 => s1(pauli::qubit_ptm_diamond(&a, &b)), 3 => s1(pauli::depolarizing_diamond(2, t(0.25), t(0.5))), 4 => s1(unitary::unitary_diamond_from_phases(&ph)),
            5 => s1(unitary::unitary_diamond_qubit(&id, &v)), 6 => s1(discrim::unitary_discrimination_from_phases(t(0.5), &ph)),
            7 => s1(discrim::unitary_discrimination_qubit(t(0.5), &id, &v)),
            8 => { eigen::hermitian_eigenvalues(2, &id, &mut x[..2]).unwrap(); fl(&x[..2]) }
            9 => { eigen::hermitian_eigen(2, &id, &mut x[..2], &mut w[..4]).unwrap(); [fl(&x[..2]), fc(&w[..4])].concat() }
            10 => { eigen::psd_sqrt(2, &id, &mut w[..4]).unwrap(); fc(&w[..4]) }
            11 => s1(norms::trace_norm(2, &id)), 12 => s1(norms::operator_norm(2, &id)), 13 => s1(norms::helstrom_success(2, t(0.5), &rho, &id)),
            14 => { choi::choi_from_kraus(2, 2, &id, &mut w[..16]).unwrap(); fc(&w[..16]) }
            15 => { choi::choi_of_unitary(2, &id, &mut w[..16]).unwrap(); fc(&w[..16]) }
            16 => { choi::choi_output_trace(2, 2, &j, &mut w[..4]).unwrap(); fc(&w[..4]) }
            17 => b2(bounds::diamond_bounds(2, 2, &j).unwrap()), 18 => b2(bounds::diamond_distance_bounds(2, 2, &j, &j).unwrap()),
            19 => s1(witness::diamond_lower_at(2, 2, &j, &rho)), 20 => s1(witness::diamond_lower_product(2, 2, &j, &ket)),
            21 => { twirl::pauli_twirl(1, &j, &mut x[..4]).unwrap(); fl(&x[..4]) }
            22 => s1(twirl::average_gate_fidelity(2, &j)), 23 => s1(norms::schatten_norm(2, &id, t(2.))), 24 => s1(norms::state_fidelity(2, &rho, &rho)),
            25 => s1(pauli::weyl_channel_diamond(2, &p, &q)), 26 => s1(pauli::dephasing_diamond(2, t(0.25), t(0.5))),
            27 => { pauli::weyl_channel_choi(2, &p, &mut w[..16]).unwrap(); fc(&w[..16]) }
            28 => { twirl::pauli_transfer_matrix(1, &j, &mut x[..16]).unwrap(); fl(&x[..16]) }
            29 => s1(twirl::process_fidelity(2, &j)), 30 => s1(twirl::unitarity(1, &j)),
            31 => s1(discrim::unitary_diamond_copies_from_phases(&ph, 3)), 32 => s1(discrim::unitary_discrimination_copies_from_phases(t(0.5), &ph, 3)),
            33 => vec![f64::from(discrim::copies_for_perfect_discrimination(&ph).unwrap())],
            34 => s1(discrim::pauli_channel_discrimination(t(0.5), 1, &p, &q)), 35 => s1(discrim::depolarizing_discrimination(t(0.5), 2, t(0.25), t(0.5))),
            _ => s1(discrim::qubit_ptm_discrimination(t(0.5), &a, &b)),
        }
    }
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    fn state_call(f: extern "C" fn(u32) -> i32, i: u32, a: &[f64]) -> (i32, Vec<f64>) {
        STATE.with(|s| s.borrow_mut().args = a.to_vec());
        let status = f(i);
        (status, STATE.with(|s| s.borrow().result.clone()))
    }
    #[test]
    fn each_function_gives_the_core_bits_in_f64_and_f32() {
        for i in 0..37 {
            let mut out = Vec::new();
            call::<f64>(i, &args(i), &mut out)
                .unwrap_or_else(|e| panic!("f64 function {i}: {e:?}"));
            assert_eq!(bits(&out), bits(&core::<f64>(i)), "f64 function {i}");
            call::<f32>(i, &args(i), &mut out)
                .unwrap_or_else(|e| panic!("f32 function {i}: {e:?}"));
            assert_eq!(bits(&out), bits(&core::<f32>(i)), "f32 function {i}");
            let (status, result) = state_call(rm_diamond_wasm_call, i, &args(i));
            assert_eq!((status, bits(&result)), (0, bits(&core::<f64>(i))));
            let (status, result) = state_call(rm_diamond_wasm_call_f32, i, &args(i));
            assert_eq!((status, bits(&result)), (0, bits(&core::<f32>(i))));
        }
    }
    #[test]
    fn a_wrong_count_or_unknown_number_gives_100_and_an_empty_result() {
        for i in 0..37 {
            let (status, result) = state_call(rm_diamond_wasm_call, i, &[]);
            // functions 4 and 33 take only a phase list: an empty list is a core error there
            let want = if i == 4 || i == 33 {
                257
            } else {
                RM_DIAMOND_WASM_BAD_CALL
            };
            assert_eq!((status, result.len()), (want, 0), "function {i}");
            let mut a = args(i);
            a.push(1.0);
            let (status, result) = state_call(rm_diamond_wasm_call, i, &a);
            assert_eq!(result.len() == 0, status != 0, "function {i}");
        }
        assert_eq!(state_call(rm_diamond_wasm_call, 37, &[]), (100, vec![]));
        assert_eq!(
            state_call(rm_diamond_wasm_call_f32, 4_000_000_000, &[1.0]),
            (100, vec![])
        );
        assert_eq!(
            state_call(rm_diamond_wasm_call, 3, &[2., 0.25, 0.5, 1.]),
            (100, vec![])
        );
        assert_eq!(
            state_call(rm_diamond_wasm_call, 3, &[2.5, 0.25, 0.5]),
            (100, vec![])
        );
        let mut out = vec![1.0];
        let long = vec![0.0; 16_777_217];
        assert_eq!(
            call::<f64>(4, &long, &mut out),
            Err(Fault::BadCall("too many values"))
        );
        assert!(out.is_empty());
    }
    fn field(d: &RmDiamondErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }
    #[test]
    fn a_core_error_per_module_gives_its_c_code_and_the_detail_field() {
        let cases: [(u32, Vec<f64>, &str); 9] = [
            (0, vec![0., 1.], "n"),
            (4, vec![], "phases"),
            (8, vec![0.], "d"),
            (11, vec![0.], "d"),
            (14, vec![0., 2.], "d_in"),
            (17, vec![0., 2.], "d_in"),
            (21, vec![0.], "n"),
            (19, vec![0., 2., 0.], "d_in"),
            (34, vec![0.5, 0., 0.], "n"),
        ];
        for (i, a, name) in cases {
            let (status, result) = state_call(rm_diamond_wasm_call, i, &a);
            let position = PARAMS[i as usize]
                .split_whitespace()
                .position(|p| p == name)
                .unwrap();
            assert_eq!(
                (status, result.len()),
                (1 + 256 * i32::try_from(position + 1).unwrap(), 0),
                "function {i}"
            );
            STATE.with(|s| {
                let st = s.borrow();
                assert_eq!(
                    (st.detail.code, field(&st.detail)),
                    (status, name.to_string())
                );
            });
        }
    }
    #[test]
    fn the_names_match_the_c_export_lines() {
        let capi = include_str!("../../capi/src/lib.rs");
        let exported: Vec<&str> = capi
            .lines()
            .filter(|l| l.starts_with("export!("))
            .filter_map(|l| l.split(", rm_diamond_").nth(1)?.split(',').next())
            .collect();
        assert_eq!(exported.len(), 23);
        for (c, name) in exported.iter().zip(FUNCTION_NAMES) {
            assert_eq!(*c, name.to_str().unwrap());
        }
        assert_eq!(FUNCTION_NAMES.len(), 37);
        assert_eq!(rm_diamond_wasm_function_count(), 37);
        assert_eq!(PARAMS.len(), 37);
    }
}
