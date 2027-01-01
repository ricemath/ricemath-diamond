//! Stateless C interface with no allocation.
#![cfg_attr(not(feature = "std"), no_std)]
mod number_forms;
pub use number_forms::*;

use core::ffi::c_char;
use ricemath_diamond::{Complex, DiamondBounds, Error, Float};
// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Successful computation.
pub const RM_DIAMOND_OK: i32 = 0;
/// Invalid input.
pub const RM_DIAMOND_INVALID_INPUT: i32 = 1;
/// No computed value.
pub const RM_DIAMOND_NO_VALUE: i32 = 2;
/// Null pointer.
pub const RM_DIAMOND_NULL_POINTER: i32 = 3;
/// Caught panic.
pub const RM_DIAMOND_PANIC: i32 = 4;
/// Unrecognized core error.
pub const RM_DIAMOND_UNKNOWN_ERROR: i32 = 5;
/// Maximum matrix dimension.
pub const RM_DIAMOND_MAX_DIM: usize = ricemath_diamond::MAX_DIM;
/// Maximum complex input length.
pub const RM_DIAMOND_MAX_ENTRIES: usize = RM_DIAMOND_MAX_DIM * RM_DIAMOND_MAX_DIM;
/// C-compatible complex number.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDiamondComplex<T> {
    /// Real part.
    pub re: T,
    /// Imaginary part.
    pub im: T,
}
/// C-compatible diamond-norm bounds.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDiamondBounds<T> {
    /// Lower bound.
    pub lower: T,
    /// Upper bound.
    pub upper: T,
}
/// Copies core bounds to the C representation.
#[must_use]
pub fn bounds_of<T: Float>(b: &DiamondBounds<T>) -> RmDiamondBounds<T> {
    RmDiamondBounds {
        lower: b.lower,
        upper: b.upper,
    }
}
/// Copies a C complex number to the core representation.
#[must_use]
pub fn complex<T: Float>(c: &RmDiamondComplex<T>) -> Complex<T> {
    Complex::new(c.re, c.im)
}
/// Copies a core complex number to the C representation.
#[must_use]
pub fn complex_of<T: Float>(c: &Complex<T>) -> RmDiamondComplex<T> {
    RmDiamondComplex { re: c.re, im: c.im }
}
fn at(kind: i32, name: &str, inputs: &[&str]) -> i32 {
    let position = inputs.iter().position(|s| *s == name);
    position
        .and_then(|i| i32::try_from(i + 1).ok())
        .map_or(kind, |i| kind + 256 * i)
}
/// Encodes the error kind and its C parameter position, when named.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_DIAMOND_INVALID_INPUT, name, inputs),
        Error::NoValue { .. } => RM_DIAMOND_NO_VALUE,
        _ => RM_DIAMOND_UNKNOWN_ERROR,
    }
}
/// Bit of `set`: `expected` holds a number.
pub const RM_DIAMOND_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` holds a number.
pub const RM_DIAMOND_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` holds a number.
pub const RM_DIAMOND_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` holds a number.
pub const RM_DIAMOND_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` holds a number.
pub const RM_DIAMOND_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail. The library writes it once per call and never reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDiamondErrorDetail {
    /// The encoded error code, as returned by the function; 0 on success.
    pub code: i32,
    /// Bits `RM_DIAMOND_DETAIL_*` of the numbers that hold a value. A number without its bit is 0.
    pub set: u32,
    /// Expected integer, when the `EXPECTED` bit is set.
    pub expected: u64,
    /// Found integer, when the `FOUND` bit is set.
    pub found: u64,
    /// Index of the entry, when the `INDEX` bit is set.
    pub index: u64,
    /// Expected real value, when the `EXPECTED_VALUE` bit is set.
    pub expected_value: f64,
    /// Found real value, when the `FOUND_VALUE` bit is set.
    pub found_value: f64,
    /// Core name of the argument, UTF-8, nul-terminated; empty when none.
    pub field: [c_char; 32],
    /// Reason, UTF-8, nul-terminated; empty when none.
    pub reason: [c_char; 128],
}
/// Error code, field name and reason of one failure.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Builds the [`Fault`] of a core error; its code is [`error_code`].
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut end = 0;
    for (i, c) in s.char_indices() {
        let e = i + c.len_utf8();
        if e < N {
            end = e;
        } else {
            break;
        }
    }
    let mut out = [0; N];
    let bytes = s.as_bytes().get(..end).unwrap_or_default();
    for (d, b) in out.iter_mut().zip(bytes) {
        *d = c_char::from_ne_bytes([*b]);
    }
    out
}
const ZERO: RmDiamondErrorDetail = RmDiamondErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
impl Fault {
    /// Copies the fault to a detail struct; the texts are cut at a character boundary.
    #[must_use]
    pub fn detail(&self) -> RmDiamondErrorDetail {
        RmDiamondErrorDetail {
            code: self.code,
            field: text(self.field),
            reason: text(self.reason),
            ..ZERO
        }
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmDiamondErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (RM_DIAMOND_OK, ZERO),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the caller guarantees a null pointer or an aligned pointer valid for one write.
        unsafe { detail.write(value) };
    }
    code
}
enum Fail {
    Core(Error),
    At(i32, &'static str, &'static str),
}
impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn run(f: impl FnOnce() -> Result<(), Fail>, inputs: &[&str]) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_DIAMOND_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(()) => Ok(()),
        Err(Fail::Core(e)) => Err(fault_of(&e, inputs)),
        Err(Fail::At(kind, name, reason)) => Err(Fault {
            code: at(kind, name, inputs),
            field: name,
            reason,
        }),
    }
}
macro_rules! ty {
    (size, $t:ty) => { usize }; (u32, $t:ty) => { u32 };
    (out_u32, $t:ty) => { *mut u32 }; (real, $t:ty) => { $t };
    (in_real, $t:ty) => { *const $t }; (out_real, $t:ty) => { *mut $t };
    (in_complex, $t:ty) => { *const RmDiamondComplex<$t> };
    (out_complex, $t:ty) => { *mut RmDiamondComplex<$t> };
    (out_bounds, $t:ty) => { *mut RmDiamondBounds<$t> };
}
macro_rules! is_null {
    (u32, $a:ident) => {
        false
    };
    (size, $a:ident) => {
        false
    };
    (real, $a:ident) => {
        false
    };
    ($kind:ident, $a:ident) => {
        $a.is_null()
    };
}
macro_rules! export {
    ($doc:literal, $f:ident, $f32:ident, $adapter:ident, ($($a:ident: $kind:ident),*)) => {
        export!(@one $doc, $f, f64, $adapter, ($($a: $kind),*));
        export!(@one $doc, $f32, f32, $adapter, ($($a: $kind),*));
    };
    (@one $doc:literal, $f:ident, $t:ty, $adapter:ident, ($($a:ident: $kind:ident),*)) => {
        #[doc = $doc]
        /// # Errors
        /// Returns an encoded error; outputs are unchanged on failure.
        /// # Safety
        /// Non-null pointers must be aligned and valid for their stated lengths, even for
        /// empty slices. Output pointers must be writable for one value. Inputs must remain
        /// readable throughout the call. Null pointers are rejected, including empty inputs.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. Overlap is not checked. One struct per call in progress.
        /// The core `reason` crosses the boundary only in the caller's struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($a: ty!($kind, $t),)* detail: *mut RmDiamondErrorDetail) -> i32 {
            let names = &[$(stringify!($a)),*];
            $(if is_null!($kind, $a) {
                return finish(Err(Fault { code: at(RM_DIAMOND_NULL_POINTER, stringify!($a), names), field: stringify!($a), reason: "the pointer is null" }), detail);
            })*
            // SAFETY: nulls were checked; caller guarantees valid input and output storage.
            finish(run(|| unsafe { crate::$adapter($($a),*) }, names), detail)
        }
    };
}
unsafe fn copy_complex<T: Float>(
    p: *const RmDiamondComplex<T>,
    len: usize,
    name: &'static str,
) -> Result<[Complex<T>; RM_DIAMOND_MAX_ENTRIES], Fail> {
    if len > RM_DIAMOND_MAX_ENTRIES {
        return Err(Fail::At(
            RM_DIAMOND_INVALID_INPUT,
            name,
            "has more than 256 entries",
        ));
    }
    // SAFETY: caller guarantees len readable entries; length is bounded before access.
    let input = unsafe { core::slice::from_raw_parts(p, len) };
    let mut work = [Complex::zero(); RM_DIAMOND_MAX_ENTRIES];
    for (dst, src) in work.iter_mut().zip(input) {
        *dst = complex(src);
    }
    Ok(work)
}
macro_rules! reals {
    ($p:ident, $len:ident) => {{
        // SAFETY: caller guarantees a non-null aligned pointer readable for the stated length.
        unsafe { core::slice::from_raw_parts($p, $len) }
    }};
}
macro_rules! adapter {
    ($name:ident, ($($a:ident: $kind:ident),*), $out:ident, $body:expr) => {
        unsafe fn $name<T: Float>($($a: ty!($kind, T)),*) -> Result<(), Fail> {
            let value = $body?;
            // SAFETY: caller guarantees a non-null, aligned output writable for one value.
            unsafe { $out.write(value); }
            Ok(())
        }
    };
}
adapter!(diagonal, (n: size, c: in_real, c_len: size, out: out_real), out, ricemath_diamond::pauli::pauli_diagonal_diamond(n, reals!(c, c_len)));
adapter!(channel, (n: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real), out, ricemath_diamond::pauli::pauli_channel_diamond(n, reals!(p, p_len), reals!(q, q_len)));
adapter!(ptm, (a: in_real, a_len: size, b: in_real, b_len: size, out: out_real), out, ricemath_diamond::pauli::qubit_ptm_diamond(reals!(a, a_len), reals!(b, b_len)));
adapter!(depolarizing, (d: size, p: real, q: real, out: out_real), out, ricemath_diamond::pauli::depolarizing_diamond(d, p, q));
adapter!(phases, (phases: in_real, phases_len: size, out: out_real), out, ricemath_diamond::unitary::unitary_diamond_from_phases(reals!(phases, phases_len)));
adapter!(discrimination, (prior: real, phases: in_real, phases_len: size, out: out_real), out, ricemath_diamond::discrim::unitary_discrimination_from_phases(prior, reals!(phases, phases_len)));
macro_rules! qubit_adapter {
    ($name:ident, ($($prior:ident: $kind:ident,)*), $module:ident, $core:ident) => {
        unsafe fn $name<T: Float>($($prior: ty!($kind, T),)* u: *const RmDiamondComplex<T>, u_len: usize, v: *const RmDiamondComplex<T>, v_len: usize, out: *mut T) -> Result<(), Fail> {
            // SAFETY: caller guarantees input storage; helper checks the limit before reading.
            let u = unsafe { copy_complex(u, u_len, "u") }?;
            // SAFETY: caller guarantees input storage; helper checks the limit before reading.
            let v = unsafe { copy_complex(v, v_len, "v") }?;
            let value = ricemath_diamond::$module::$core($($prior,)* u.get(..u_len).ok_or(Fail::At(1, "u", "has more than 256 entries"))?, v.get(..v_len).ok_or(Fail::At(1, "v", "has more than 256 entries"))?)?;
            // SAFETY: caller guarantees aligned output writable for one value.
            unsafe { out.write(value); }
            Ok(())
        }
    };
}
qubit_adapter!(unitary, (), unitary, unitary_diamond_qubit);
qubit_adapter!(discrimination_qubit, (prior: real,), discrim, unitary_discrimination_qubit);
// C group: Pauli channels
export!("Pauli-diagonal diamond norm.", rm_diamond_pauli_diagonal_diamond, rm_diamond_pauli_diagonal_diamond_f32, diagonal, (n: size, c: in_real, c_len: size, out: out_real));
export!("Pauli channel diamond distance.", rm_diamond_pauli_channel_diamond, rm_diamond_pauli_channel_diamond_f32, channel, (n: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real));
export!("Qubit PTM diamond distance.", rm_diamond_qubit_ptm_diamond, rm_diamond_qubit_ptm_diamond_f32, ptm, (a: in_real, a_len: size, b: in_real, b_len: size, out: out_real));
export!("Depolarizing diamond distance.", rm_diamond_depolarizing_diamond, rm_diamond_depolarizing_diamond_f32, depolarizing, (d: size, p: real, q: real, out: out_real));
// C group: Unitary channels
export!("Unitary diamond distance from phases.", rm_diamond_unitary_diamond_from_phases, rm_diamond_unitary_diamond_from_phases_f32, phases, (phases: in_real, phases_len: size, out: out_real));
export!("Qubit unitary diamond distance.", rm_diamond_unitary_diamond_qubit, rm_diamond_unitary_diamond_qubit_f32, unitary, (u: in_complex, u_len: size, v: in_complex, v_len: size, out: out_real));
// C group: Unitary discrimination
export!("Unitary discrimination from phases.", rm_diamond_unitary_discrimination_from_phases, rm_diamond_unitary_discrimination_from_phases_f32, discrimination, (prior: real, phases: in_real, phases_len: size, out: out_real));
export!("Qubit unitary discrimination.", rm_diamond_unitary_discrimination_qubit, rm_diamond_unitary_discrimination_qubit_f32, discrimination_qubit, (prior: real, u: in_complex, u_len: size, v: in_complex, v_len: size, out: out_real));
macro_rules! inputs {
    ($a:ident, $len:ident) => {
        // SAFETY: caller guarantees storage; copy_complex rejects excessive lengths before reads.
        let $a = unsafe { copy_complex($a, $len, stringify!($a)) }?;
        let $a = $a
            .get(..$len)
            .ok_or(Fail::At(1, stringify!($a), "has more than 256 entries"))?;
    };
}
fn room<T>(work: &mut [T], len: usize) -> &mut [T] {
    let n = len.min(work.len());
    work.split_at_mut(n).0
}
unsafe fn write_complex<T: Float>(out: *mut RmDiamondComplex<T>, work: &[Complex<T>], n: usize) {
    for (i, value) in work.iter().take(n).enumerate() {
        // SAFETY: the successful core call established capacity for n entries; caller guarantees storage.
        unsafe { out.wrapping_add(i).write(complex_of(value)) };
    }
}
unsafe fn eigenvalues<T: Float>(
    d: usize,
    a: *const RmDiamondComplex<T>,
    a_len: usize,
    values: *mut T,
    values_len: usize,
) -> Result<(), Fail> {
    inputs!(a, a_len);
    let mut work = [T::ZERO; RM_DIAMOND_MAX_DIM];
    ricemath_diamond::hermitian_eigenvalues(d, a, room(&mut work, values_len))?;
    // SAFETY: successful core validation established capacity for d entries; work is distinct storage.
    unsafe { core::ptr::copy_nonoverlapping(work.as_ptr(), values, d) };
    Ok(())
}
unsafe fn eigen<T: Float>(
    d: usize,
    a: *const RmDiamondComplex<T>,
    a_len: usize,
    values: *mut T,
    values_len: usize,
    vectors: *mut RmDiamondComplex<T>,
    vectors_len: usize,
) -> Result<(), Fail> {
    inputs!(a, a_len);
    let mut vals = [T::ZERO; RM_DIAMOND_MAX_DIM];
    let mut vecs = [Complex::zero(); RM_DIAMOND_MAX_ENTRIES];
    ricemath_diamond::hermitian_eigen(
        d,
        a,
        room(&mut vals, values_len),
        room(&mut vecs, vectors_len),
    )?;
    // SAFETY: successful core validation established capacity for d entries; vals is distinct storage.
    unsafe { core::ptr::copy_nonoverlapping(vals.as_ptr(), values, d) };
    // SAFETY: successful core validation established capacity for d*d entries.
    unsafe { write_complex(vectors, &vecs, d * d) };
    Ok(())
}
macro_rules! matrix_output {
    ($name:ident, $module:ident, $core:ident, ($($d:ident),+), $a:ident, $len:ident, $count:expr) => {
        unsafe fn $name<T: Float>($($d: usize,)+ $a: *const RmDiamondComplex<T>, $len: usize, out: *mut RmDiamondComplex<T>, out_len: usize) -> Result<(), Fail> {
            inputs!($a, $len);
            let mut work = [Complex::zero(); RM_DIAMOND_MAX_ENTRIES];
            ricemath_diamond::$module::$core($($d,)+ $a, room(&mut work, out_len))?;
            // SAFETY: successful core validation established capacity for the required entries.
            unsafe { write_complex(out, &work, $count) };
            Ok(())
        }
    };
}
matrix_output!(sqrt, eigen, psd_sqrt, (d), a, a_len, d * d);
matrix_output!(
    kraus,
    choi,
    choi_from_kraus,
    (d_in, d_out),
    kraus,
    kraus_len,
    (d_in * d_out) * (d_in * d_out)
);
matrix_output!(
    choi_unitary,
    choi,
    choi_of_unitary,
    (d),
    u,
    u_len,
    d * d * d * d
);
matrix_output!(
    output_trace,
    choi,
    choi_output_trace,
    (d_in, d_out),
    j,
    j_len,
    d_in * d_in
);
macro_rules! norm_adapter {
    ($name:ident, $core:ident) => {
        unsafe fn $name<T: Float>(
            d: usize,
            a: *const RmDiamondComplex<T>,
            a_len: usize,
            out: *mut T,
        ) -> Result<(), Fail> {
            inputs!(a, a_len);
            let value = ricemath_diamond::$core(d, a)?;
            // SAFETY: caller guarantees aligned output writable for one value.
            unsafe { out.write(value) };
            Ok(())
        }
    };
}
norm_adapter!(trace_norm, trace_norm);
norm_adapter!(operator_norm, operator_norm);
unsafe fn helstrom<T: Float>(
    d: usize,
    prior: T,
    rho: *const RmDiamondComplex<T>,
    rho_len: usize,
    sigma: *const RmDiamondComplex<T>,
    sigma_len: usize,
    out: *mut T,
) -> Result<(), Fail> {
    inputs!(rho, rho_len);
    inputs!(sigma, sigma_len);
    let value = ricemath_diamond::helstrom_success(d, prior, rho, sigma)?;
    // SAFETY: caller guarantees aligned output writable for one value.
    unsafe { out.write(value) };
    Ok(())
}
// C group: Eigen decomposition and norms
export!("Hermitian eigenvalues.", rm_diamond_hermitian_eigenvalues, rm_diamond_hermitian_eigenvalues_f32, eigenvalues, (d: size, a: in_complex, a_len: size, values: out_real, values_len: size));
export!("Hermitian eigen decomposition.", rm_diamond_hermitian_eigen, rm_diamond_hermitian_eigen_f32, eigen, (d: size, a: in_complex, a_len: size, values: out_real, values_len: size, vectors: out_complex, vectors_len: size));
export!("Positive semidefinite square root.", rm_diamond_psd_sqrt, rm_diamond_psd_sqrt_f32, sqrt, (d: size, a: in_complex, a_len: size, out: out_complex, out_len: size));
export!("Hermitian trace norm.", rm_diamond_trace_norm, rm_diamond_trace_norm_f32, trace_norm, (d: size, a: in_complex, a_len: size, out: out_real));
export!("Hermitian operator norm.", rm_diamond_operator_norm, rm_diamond_operator_norm_f32, operator_norm, (d: size, a: in_complex, a_len: size, out: out_real));
export!("Helstrom success probability.", rm_diamond_helstrom_success, rm_diamond_helstrom_success_f32, helstrom, (d: size, prior: real, rho: in_complex, rho_len: size, sigma: in_complex, sigma_len: size, out: out_real));
// C group: Choi matrices
export!("Choi matrix from Kraus operators.", rm_diamond_choi_from_kraus, rm_diamond_choi_from_kraus_f32, kraus, (d_in: size, d_out: size, kraus: in_complex, kraus_len: size, out: out_complex, out_len: size));
export!("Choi matrix of a unitary channel.", rm_diamond_choi_of_unitary, rm_diamond_choi_of_unitary_f32, choi_unitary, (d: size, u: in_complex, u_len: size, out: out_complex, out_len: size));
export!("Partial trace over the Choi output.", rm_diamond_choi_output_trace, rm_diamond_choi_output_trace_f32, output_trace, (d_in: size, d_out: size, j: in_complex, j_len: size, out: out_complex, out_len: size));
unsafe fn bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j: *const RmDiamondComplex<T>,
    j_len: usize,
    out: *mut RmDiamondBounds<T>,
) -> Result<(), Fail> {
    inputs!(j, j_len);
    let value = bounds_of(&ricemath_diamond::bounds::diamond_bounds(d_in, d_out, j)?);
    // SAFETY: caller guarantees aligned output writable for one value.
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn distance_bounds<T: Float>(
    d_in: usize,
    d_out: usize,
    j1: *const RmDiamondComplex<T>,
    j1_len: usize,
    j2: *const RmDiamondComplex<T>,
    j2_len: usize,
    out: *mut RmDiamondBounds<T>,
) -> Result<(), Fail> {
    inputs!(j1, j1_len);
    inputs!(j2, j2_len);
    let value = bounds_of(&ricemath_diamond::bounds::diamond_distance_bounds(
        d_in, d_out, j1, j2,
    )?);
    // SAFETY: caller guarantees aligned output writable for one value.
    unsafe { out.write(value) };
    Ok(())
}
macro_rules! witness_adapter {
    ($name:ident, $core:ident, $input:ident, $len:ident) => {
        unsafe fn $name<T: Float>(
            d_in: usize,
            d_out: usize,
            j: *const RmDiamondComplex<T>,
            j_len: usize,
            $input: *const RmDiamondComplex<T>,
            $len: usize,
            out: *mut T,
        ) -> Result<(), Fail> {
            inputs!(j, j_len);
            inputs!($input, $len);
            let value = ricemath_diamond::witness::$core(d_in, d_out, j, $input)?;
            // SAFETY: caller guarantees aligned output writable for one value.
            unsafe { out.write(value) };
            Ok(())
        }
    };
}
witness_adapter!(lower_at, diamond_lower_at, sigma, sigma_len);
witness_adapter!(lower_product, diamond_lower_product, ket, ket_len);
unsafe fn twirl<T: Float>(
    n: usize,
    j: *const RmDiamondComplex<T>,
    j_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Fail> {
    inputs!(j, j_len);
    let mut work = [T::ZERO; RM_DIAMOND_MAX_DIM];
    ricemath_diamond::twirl::pauli_twirl(n, j, room(&mut work, out_len))?;
    // SAFETY: core validation established capacity for 4^n entries; work is distinct storage.
    unsafe { core::ptr::copy_nonoverlapping(work.as_ptr(), out, 1 << (2 * n)) };
    Ok(())
}
norm_adapter!(fidelity, average_gate_fidelity);
// C group: Diamond bounds and input witnesses
export!("Choi diamond-norm bounds.", rm_diamond_diamond_bounds, rm_diamond_diamond_bounds_f32, bounds, (d_in: size, d_out: size, j: in_complex, j_len: size, out: out_bounds));
export!("Choi diamond-distance bounds.", rm_diamond_diamond_distance_bounds, rm_diamond_diamond_distance_bounds_f32, distance_bounds, (d_in: size, d_out: size, j1: in_complex, j1_len: size, j2: in_complex, j2_len: size, out: out_bounds));
export!("Diamond lower bound at a reference state.", rm_diamond_diamond_lower_at, rm_diamond_diamond_lower_at_f32, lower_at, (d_in: size, d_out: size, j: in_complex, j_len: size, sigma: in_complex, sigma_len: size, out: out_real));
export!("Diamond lower bound at a product input.", rm_diamond_diamond_lower_product, rm_diamond_diamond_lower_product_f32, lower_product, (d_in: size, d_out: size, j: in_complex, j_len: size, ket: in_complex, ket_len: size, out: out_real));
// C group: Pauli twirl and fidelity
export!("Pauli twirl probabilities.", rm_diamond_pauli_twirl, rm_diamond_pauli_twirl_f32, twirl, (n: size, j: in_complex, j_len: size, out: out_real, out_len: size));
export!("Average gate fidelity against identity.", rm_diamond_average_gate_fidelity, rm_diamond_average_gate_fidelity_f32, fidelity, (d: size, j: in_complex, j_len: size, out: out_real));
unsafe fn schatten<T: Float>(
    d: usize,
    a: *const RmDiamondComplex<T>,
    a_len: usize,
    p: T,
    out: *mut T,
) -> Result<(), Fail> {
    inputs!(a, a_len);
    let value = ricemath_diamond::norms::schatten_norm(d, a, p)?;
    // SAFETY: caller guarantees aligned output writable for one value.
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn fidelity_of_states<T: Float>(
    d: usize,
    rho: *const RmDiamondComplex<T>,
    rho_len: usize,
    sigma: *const RmDiamondComplex<T>,
    sigma_len: usize,
    out: *mut T,
) -> Result<(), Fail> {
    inputs!(rho, rho_len);
    inputs!(sigma, sigma_len);
    let value = ricemath_diamond::norms::state_fidelity(d, rho, sigma)?;
    // SAFETY: caller guarantees aligned output writable for one value.
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn weyl_choi<T: Float>(
    d: usize,
    p: *const T,
    p_len: usize,
    out: *mut RmDiamondComplex<T>,
    out_len: usize,
) -> Result<(), Fail> {
    let mut work = [Complex::zero(); RM_DIAMOND_MAX_ENTRIES];
    ricemath_diamond::pauli::weyl_channel_choi(d, reals!(p, p_len), room(&mut work, out_len))?;
    // SAFETY: successful core validation established capacity for d^4 entries (d at most 4).
    unsafe { write_complex(out, &work, d * d * d * d) };
    Ok(())
}
adapter!(weyl, (d: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real), out, ricemath_diamond::pauli::weyl_channel_diamond(d, reals!(p, p_len), reals!(q, q_len)));
adapter!(dephasing, (d: size, p: real, q: real, out: out_real), out, ricemath_diamond::pauli::dephasing_diamond(d, p, q));
// C group: Python binding additions
export!("Schatten norm of a Hermitian matrix.", rm_diamond_schatten_norm, rm_diamond_schatten_norm_f32, schatten, (d: size, a: in_complex, a_len: size, p: real, out: out_real));
export!("Fidelity of two states.", rm_diamond_state_fidelity, rm_diamond_state_fidelity_f32, fidelity_of_states, (d: size, rho: in_complex, rho_len: size, sigma: in_complex, sigma_len: size, out: out_real));
export!("Weyl channel diamond distance.", rm_diamond_weyl_channel_diamond, rm_diamond_weyl_channel_diamond_f32, weyl, (d: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real));
export!("Dephasing diamond distance.", rm_diamond_dephasing_diamond, rm_diamond_dephasing_diamond_f32, dephasing, (d: size, p: real, q: real, out: out_real));
export!("Choi matrix of a Weyl channel.", rm_diamond_weyl_channel_choi, rm_diamond_weyl_channel_choi_f32, weyl_choi, (d: size, p: in_real, p_len: size, out: out_complex, out_len: size));
// C group: Python part 2 additions
unsafe fn pauli_transfer_matrix<T: Float>(
    n: usize,
    j: *const RmDiamondComplex<T>,
    j_len: usize,
    out: *mut T,
    out_len: usize,
) -> Result<(), Fail> {
    inputs!(j, j_len);
    let mut work = [T::ZERO; RM_DIAMOND_MAX_ENTRIES];
    ricemath_diamond::twirl::pauli_transfer_matrix(n, j, room(&mut work, out_len))?;
    // SAFETY: core validation established capacity for 16^n entries; work is distinct storage.
    unsafe { core::ptr::copy_nonoverlapping(work.as_ptr(), out, 1 << (4 * n)) };
    Ok(())
}
macro_rules! twirl_scalar {
    ($name:ident, $dimension:ident) => {
        unsafe fn $name<T: Float>(
            $dimension: usize,
            j: *const RmDiamondComplex<T>,
            j_len: usize,
            out: *mut T,
        ) -> Result<(), Fail> {
            inputs!(j, j_len);
            let value = ricemath_diamond::twirl::$name($dimension, j)?;
            // SAFETY: caller guarantees aligned output writable for one value.
            unsafe { out.write(value) };
            Ok(())
        }
    };
}
twirl_scalar!(process_fidelity, d);
twirl_scalar!(unitarity, n);
adapter!(unitary_diamond_copies_from_phases, (phases: in_real, phases_len: size, copies: u32, out: out_real), out, ricemath_diamond::discrim::unitary_diamond_copies_from_phases(reals!(phases, phases_len), copies));
adapter!(unitary_discrimination_copies_from_phases, (prior: real, phases: in_real, phases_len: size, copies: u32, out: out_real), out, ricemath_diamond::discrim::unitary_discrimination_copies_from_phases(prior, reals!(phases, phases_len), copies));
adapter!(copies_for_perfect_discrimination, (phases: in_real, phases_len: size, out: out_u32), out, ricemath_diamond::discrim::copies_for_perfect_discrimination(reals!(phases, phases_len)));
adapter!(pauli_channel_discrimination, (prior: real, n: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real), out, ricemath_diamond::discrim::pauli_channel_discrimination(prior, n, reals!(p, p_len), reals!(q, q_len)));
adapter!(depolarizing_discrimination, (prior: real, d: size, p: real, q: real, out: out_real), out, ricemath_diamond::discrim::depolarizing_discrimination(prior, d, p, q));
adapter!(qubit_ptm_discrimination, (prior: real, a: in_real, a_len: size, b: in_real, b_len: size, out: out_real), out, ricemath_diamond::discrim::qubit_ptm_discrimination(prior, reals!(a, a_len), reals!(b, b_len)));
export!("Pauli transfer matrix.", rm_diamond_pauli_transfer_matrix, rm_diamond_pauli_transfer_matrix_f32, pauli_transfer_matrix, (n: size, j: in_complex, j_len: size, out: out_real, out_len: size));
export!("Process fidelity.", rm_diamond_process_fidelity, rm_diamond_process_fidelity_f32, process_fidelity, (d: size, j: in_complex, j_len: size, out: out_real));
export!("Unitarity.", rm_diamond_unitarity, rm_diamond_unitarity_f32, unitarity, (n: size, j: in_complex, j_len: size, out: out_real));
export!("Unitary diamond copies from phases.", rm_diamond_unitary_diamond_copies_from_phases, rm_diamond_unitary_diamond_copies_from_phases_f32, unitary_diamond_copies_from_phases, (phases: in_real, phases_len: size, copies: u32, out: out_real));
export!("Unitary discrimination copies from phases.", rm_diamond_unitary_discrimination_copies_from_phases, rm_diamond_unitary_discrimination_copies_from_phases_f32, unitary_discrimination_copies_from_phases, (prior: real, phases: in_real, phases_len: size, copies: u32, out: out_real));
export!("Copies for perfect discrimination.", rm_diamond_copies_for_perfect_discrimination, rm_diamond_copies_for_perfect_discrimination_f32, copies_for_perfect_discrimination, (phases: in_real, phases_len: size, out: out_u32));
export!("Pauli channel discrimination.", rm_diamond_pauli_channel_discrimination, rm_diamond_pauli_channel_discrimination_f32, pauli_channel_discrimination, (prior: real, n: size, p: in_real, p_len: size, q: in_real, q_len: size, out: out_real));
export!("Depolarizing discrimination.", rm_diamond_depolarizing_discrimination, rm_diamond_depolarizing_discrimination_f32, depolarizing_discrimination, (prior: real, d: size, p: real, q: real, out: out_real));
export!("Qubit ptm discrimination.", rm_diamond_qubit_ptm_discrimination, rm_diamond_qubit_ptm_discrimination_f32, qubit_ptm_discrimination, (prior: real, a: in_real, a_len: size, b: in_real, b_len: size, out: out_real));
/// Returns the kind from an encoded error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static nul-terminated name for the kind of an encoded error.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_error_kind_name(code: i32) -> *const c_char {
    match rm_diamond_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_diamond::VERSION.len() + 1] = const {
    let mut source = ricemath_diamond::VERSION.as_bytes();
    let mut bytes = [0; ricemath_diamond::VERSION.len() + 1];
    let mut output: &mut [u8] = &mut bytes;
    while let (Some((src, rest)), Some((dst, tail))) =
        (source.split_first(), output.split_first_mut())
    {
        *dst = *src;
        source = rest;
        output = tail;
    }
    bytes
};
/// Returns the static nul-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_diamond_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! check {
        ($t:ty; $f:ident, $expected:expr, $($arg:expr),*) => {
            check!(@call $t; 0, $expected, $f, $($arg),*);
        };
        (@bad $t:ty; $code:expr, $f:ident, $($arg:expr),*) => {
            check!(@call $t; $code, <$t>::from_f64(-99.0), $f, $($arg),*);
        };
        (@call $t:ty; $code:expr, $expected:expr, $f:ident, $($arg:expr),*) => {{
            let mut out: $t = -99.0;
            // SAFETY: input arrays live through the call; excessive complex lengths are rejected before reads.
            let code = unsafe { $f($($arg,)* &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, $code);
            assert_eq!(out.to_bits(), $expected.to_bits());
        }};
    }
    fn junk() -> RmDiamondErrorDetail {
        RmDiamondErrorDetail {
            code: -1,
            set: 99,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [90; 32],
            reason: [90; 128],
        }
    }
    fn str_of<const N: usize>(a: &[c_char; N]) -> &str {
        let bytes: Vec<u8> = a.iter().map(|c| c.to_ne_bytes()[0]).collect();
        let n = bytes.iter().position(|b| *b == 0).expect("nul at the end");
        assert!(bytes[n..].iter().all(|b| *b == 0));
        let leaked: &'static [u8] = Vec::leak(bytes);
        core::str::from_utf8(&leaked[..n]).expect("utf8")
    }
    /// Calls with a detail struct and with null; both give the same code and keep `out`.
    macro_rules! det {
        ($t:ty; $f:ident, $code:expr, $field:expr, $reason:expr, $($arg:expr),*) => {{
            let mut d = junk();
            let mut out: $t = -99.0;
            // SAFETY: inputs live through the call; d and out are distinct valid storage.
            let code = unsafe { $f($($arg,)* &raw mut out, &raw mut d) };
            assert_eq!(code, $code);
            assert_eq!(out.to_bits(), <$t>::from_f64(-99.0).to_bits());
            assert_eq!((d.code, d.set, d.expected, d.found, d.index), ($code, 0, 0, 0, 0));
            assert_eq!(str_of(&d.field), $field);
            assert_eq!(str_of(&d.reason), $reason);
            let mut out2: $t = -99.0;
            // SAFETY: as above, with a null detail.
            let code2 = unsafe { $f($($arg,)* &raw mut out2, core::ptr::null_mut()) };
            assert_eq!(code2, $code);
            assert_eq!(out2.to_bits(), out.to_bits());
        }};
    }
    macro_rules! cases {
        ($module:ident; $t:ty, $diag:ident, $channel:ident, $ptm:ident, $dep:ident, $ph:ident, $unit:ident, $disc:ident, $du:ident) => {
            mod $module {
                use super::*;
                type T = $t;
                fn matrices() -> ([RmDiamondComplex<T>; 4], [RmDiamondComplex<T>; 4]) {
                    let z = RmDiamondComplex { re: 0.0, im: 0.0 };
                    let one = RmDiamondComplex { re: 1.0, im: 0.0 };
                    let h = Float::sqrt(0.5);
                    (
                        [one, z, z, one],
                        [one, z, z, RmDiamondComplex { re: h, im: h }],
                    )
                }
                #[test]
                fn core_bits() {
                    let c: [T; 4] = [0.5, -0.5, 0.0, 0.0];
                    let p: [T; 4] = [0.7, 0.1, 0.1, 0.1];
                    let q: [T; 4] = [0.4, 0.2, 0.2, 0.2];
                    let a: [T; 3] = [0.9, 0.8, 0.7];
                    let b: [T; 3] = [0.1, 0.2, 0.3];
                    let phases: [T; 2] = [0.0, T::from_f64(core::f64::consts::FRAC_PI_4)];
                    let (u, v) = matrices();
                    check!(T; $diag, ricemath_diamond::pauli::pauli_diagonal_diamond(1, &c).unwrap(), 1, (&raw const c).cast(), 4);
                    check!(T; $channel, ricemath_diamond::pauli::pauli_channel_diamond(1, &p, &q).unwrap(), 1, (&raw const p).cast(), 4, (&raw const q).cast(), 4);
                    check!(T; $ptm, ricemath_diamond::pauli::qubit_ptm_diamond(&a, &b).unwrap(), (&raw const a).cast(), 3, (&raw const b).cast(), 3);
                    check!(T; $dep, ricemath_diamond::pauli::depolarizing_diamond(2, T::from_f64(0.1), T::from_f64(0.3)).unwrap(), 2, 0.1, 0.3);
                    check!(T; $ph, ricemath_diamond::unitary::unitary_diamond_from_phases(&phases).unwrap(), (&raw const phases).cast(), 2);
                    check!(T; $unit, ricemath_diamond::unitary::unitary_diamond_qubit(&u.map(|x| complex(&x)), &v.map(|x| complex(&x))).unwrap(), (&raw const u).cast(), 4, (&raw const v).cast(), 4);
                    check!(T; $disc, ricemath_diamond::discrim::unitary_discrimination_from_phases(T::from_f64(0.3), &phases).unwrap(), 0.3, (&raw const phases).cast(), 2);
                    check!(T; $du, ricemath_diamond::discrim::unitary_discrimination_qubit(T::from_f64(0.3), &u.map(|x| complex(&x)), &v.map(|x| complex(&x))).unwrap(), 0.3, (&raw const u).cast(), 4, (&raw const v).cast(), 4);
                }
                #[test]
                fn exact_values() {
                    let p: [T; 4] = [1.0, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0, 1.0, 0.0, 0.0];
                    let (u, _) = matrices();
                    let c: [T; 4] = [0.5, -0.5, 0.0, 0.0];
                    let ones: [T; 3] = [1.0; 3];
                    let zeros: [T; 3] = [0.0; 3];
                    check!(T; $diag, T::ONE, 1, (&raw const c).cast(), 4);
                    check!(T; $channel, T::TWO, 1, (&raw const p).cast(), 4, (&raw const q).cast(), 4);
                    check!(T; $ptm, T::from_f64(1.5), (&raw const ones).cast(), 3, (&raw const zeros).cast(), 3);
                    check!(T; $disc, T::HALF, 0.5, (&raw const zeros).cast(), 2);
                    check!(T; $du, T::from_f64(0.75), 0.75, (&raw const u).cast(), 4, (&raw const u).cast(), 4);
                }
                #[test]
                fn details() {
                    let q: [T; 4] = [0.0; 4];
                    let bad_p: [T; 4] = [1.5, 0.0, 0.0, 0.0];
                    let big = [RmDiamondComplex { re: T::ONE, im: T::ZERO }; 257];
                    let (u, _) = matrices();
                    det!(T; $diag, 257, "n", "must be in 1..=4", 5, (&raw const q).cast(), 4);
                    det!(T; $disc, 257, "prior", "must be finite and in [0, 1]", 1.5, (&raw const q).cast(), 2);
                    det!(T; $channel, 513, "p", "each entry must be in [0, 1]", 1, (&raw const bad_p).cast(), 4, (&raw const q).cast(), 4);
                    det!(T; $unit, 257, "u", "has more than 256 entries", (&raw const big).cast(), 257, (&raw const u).cast(), 4);
                    det!(T; $ph, 259, "phases", "the pointer is null", core::ptr::null(), 2);
                    let mut d = junk();
                    // SAFETY: null output is rejected before any access.
                    let code = unsafe { $ph((&raw const q).cast(), 2, core::ptr::null_mut(), &raw mut d) };
                    assert_eq!((code, d.code, str_of(&d.field), str_of(&d.reason)), (771, 771, "out", "the pointer is null"));
                    // a success clears the struct
                    let phases: [T; 2] = [0.0, 0.5];
                    let mut d = junk();
                    let mut out: T = 0.0;
                    // SAFETY: valid inputs and distinct storage.
                    let code = unsafe { $ph((&raw const phases).cast(), 2, &raw mut out, &raw mut d) };
                    assert_eq!(code, 0);
                    assert_eq!(d, ZERO);
                }
                #[test]
                fn errors_preserve_output() {
                    let p: [T; 4] = [1.5, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0; 4];
                    let (u, v) = matrices();
                    let long: [T; 17] = [0.0; 17];
                    let invalid = [RmDiamondComplex { re: T::ONE, im: T::ZERO }; 4];
                    check!(@bad T; 257, $diag, 5, (&raw const q).cast(), 4);
                    check!(@bad T; 513, $diag, 1, (&raw const q).cast(), 3);
                    check!(@bad T; 513, $channel, 1, (&raw const p).cast(), 4, (&raw const q).cast(), 4);
                    check!(@bad T; 1025, $channel, 1, (&raw const q).cast(), 4, (&raw const q).cast(), 3);
                    check!(@bad T; 257, $dep, 17, 0.1, 0.3);
                    check!(@bad T; 513, $dep, 2, T::NAN, 0.3);
                    check!(@bad T; 257, $ph, (&raw const q).cast(), 0);
                    check!(@bad T; 257, $ph, (&raw const long).cast(), 17);
                    check!(@bad T; 257, $disc, 1.5, (&raw const q).cast(), 2);
                    check!(@bad T; 257, $unit, (&raw const invalid).cast(), 4, (&raw const v).cast(), 4);
                    check!(@bad T; 257, $unit, (&raw const u).cast(), 257, (&raw const v).cast(), 4);
                    check!(@bad T; 769, $unit, (&raw const u).cast(), 4, (&raw const v).cast(), 3);
                    check!(@bad T; 259, $ph, core::ptr::null(), 2);
                    check!(@bad T; 259, $ph, core::ptr::null(), 0);
                    // SAFETY: null pointers must be rejected before any access.
                    assert_eq!(unsafe { $ph((&raw const q).cast(), 2, core::ptr::null_mut(), core::ptr::null_mut()) }, 771);
                    assert_eq!(
                        // SAFETY: the first null pointer is rejected before any access.
                        unsafe {
                            $unit(core::ptr::null(), 4, (&raw const v).cast(), 4, core::ptr::null_mut(), core::ptr::null_mut())
                        },
                        259
                    );
                }
            }
        };
    }
    cases!(double; f64, rm_diamond_pauli_diagonal_diamond, rm_diamond_pauli_channel_diamond, rm_diamond_qubit_ptm_diamond, rm_diamond_depolarizing_diamond, rm_diamond_unitary_diamond_from_phases, rm_diamond_unitary_diamond_qubit, rm_diamond_unitary_discrimination_from_phases, rm_diamond_unitary_discrimination_qubit);
    cases!(single; f32, rm_diamond_pauli_diagonal_diamond_f32, rm_diamond_pauli_channel_diamond_f32, rm_diamond_qubit_ptm_diamond_f32, rm_diamond_depolarizing_diamond_f32, rm_diamond_unitary_diamond_from_phases_f32, rm_diamond_unitary_diamond_qubit_f32, rm_diamond_unitary_discrimination_from_phases_f32, rm_diamond_unitary_discrimination_qubit_f32);
    macro_rules! output_bits {
        (real, $a:expr) => {
            $a.map(T::to_bits)
        };
        (complex, $a:expr) => {
            $a.map(|c| (c.re.to_bits(), c.im.to_bits()))
        };
    }
    macro_rules! buffer {
        ($kind:ident, $f:ident, $expected:expr, $code:expr; $($arg:expr),*) => {{
            let expected = $expected;
            let mut out = expected.map(|_| marker!($kind));
            // SAFETY: arrays remain valid through the call; oversized inputs are rejected before reads.
            let code = unsafe { $f($($arg,)* out.as_mut_ptr(), out.len(), core::ptr::null_mut()) };
            assert_eq!(code, $code);
            assert_eq!(output_bits!($kind, out), output_bits!($kind, expected));
        }};
    }
    macro_rules! marker {
        (real) => {
            T::from_f64(-99.0)
        };
        (complex) => {
            RmDiamondComplex {
                re: T::from_f64(-99.0),
                im: T::from_f64(77.0),
            }
        };
    }
    macro_rules! matrix_cases {
        ($module:ident; $t:ty, $ev:ident, $eig:ident, $sqrt:ident, $tn:ident, $on:ident, $hs:ident, $ck:ident, $cu:ident, $ct:ident) => {
            mod $module {
                use super::*;
                type T = $t;
                fn c(re: T, im: T) -> RmDiamondComplex<T> { RmDiamondComplex { re, im } }
                fn a() -> [RmDiamondComplex<T>; 4] { [c(2.0, 0.0), c(0.0, -1.0), c(0.0, 1.0), c(2.0, 0.0)] }
                fn id() -> [RmDiamondComplex<T>; 4] { [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)] }
                #[test]
                fn eigen_norm_bits_and_tails() {
                    let r = [c(3.0, 0.0), c(1.0, -0.5), c(-0.25, 0.75), c(1.0, 0.5), c(4.0, 0.0), c(0.5, -1.0), c(-0.25, -0.75), c(0.5, 1.0), c(5.0, 0.0)];
                    for (d, input) in [(2, a().as_slice()), (3, r.as_slice())] {
                        let core = input.iter().map(complex).collect::<Vec<_>>();
                        let mut expected = [marker!(real); 18];
                        ricemath_diamond::hermitian_eigenvalues(d, &core, &mut expected).unwrap();
                        buffer!(real, $ev, expected, 0; d, input.as_ptr(), input.len());
                        let mut vectors = [Complex::new(-99.0, 77.0); 258];
                        ricemath_diamond::hermitian_eigen(d, &core, &mut expected, &mut vectors).unwrap();
                        let (mut values, mut out) = ([marker!(real); 18], [marker!(complex); 258]);
                        // SAFETY: all input and output arrays are distinct and live throughout the call.
                        assert_eq!(unsafe { $eig(d, input.as_ptr(), input.len(), values.as_mut_ptr(), values.len(), out.as_mut_ptr(), out.len(), core::ptr::null_mut()) }, 0);
                        assert_eq!(output_bits!(real, values), output_bits!(real, expected));
                        assert_eq!(output_bits!(complex, out), output_bits!(complex, vectors.map(|x| complex_of(&x))));
                        check!(T; $tn, ricemath_diamond::trace_norm(d, &core).unwrap(), d, input.as_ptr(), input.len());
                        check!(T; $on, ricemath_diamond::operator_norm(d, &core).unwrap(), d, input.as_ptr(), input.len());
                    }
                }
                #[test]
                fn sqrt_and_helstrom_bits() {
                    let diag = [c(4.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(9.0, 0.0)];
                    for input in [diag, a()] {
                        let mut expected = [Complex::new(-99.0, 77.0); 258];
                        ricemath_diamond::psd_sqrt(2, &input.map(|x| complex(&x)), &mut expected).unwrap();
                        buffer!(complex, $sqrt, expected.map(|x| complex_of(&x)), 0; 2, input.as_ptr(), 4);
                    }
                    let rho = [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(0.0, 0.0)];
                    let sigma = [c(0.5, 0.0); 4];
                    check!(T; $hs, ricemath_diamond::helstrom_success(2, 0.3, &rho.map(|x| complex(&x)), &sigma.map(|x| complex(&x))).unwrap(), 2, 0.3, rho.as_ptr(), 4, sigma.as_ptr(), 4);
                }
                #[test]
                fn choi_bits_and_tails() {
                    let z = c(0.0, 0.0);
                    let kraus = [c(1.0, 0.0), z, z, c(Float::sqrt(0.75), 0.0), z, c(0.5, 0.0), z, z];
                    let mut expected = [Complex::new(-99.0, 77.0); 258];
                    ricemath_diamond::choi_from_kraus(2, 2, &kraus.map(|x| complex(&x)), &mut expected).unwrap();
                    buffer!(complex, $ck, expected.map(|x| complex_of(&x)), 0; 2, 2, kraus.as_ptr(), 8);
                    let mut t = id();
                    t[3] = c(Float::sqrt(0.5), Float::sqrt(0.5));
                    for u in [id(), t] {
                        ricemath_diamond::choi_of_unitary(2, &u.map(|x| complex(&x)), &mut expected).unwrap();
                        buffer!(complex, $cu, expected.map(|x| complex_of(&x)), 0; 2, u.as_ptr(), 4);
                    }
                    let mut j = [Complex::zero(); 16];
                    ricemath_diamond::choi_of_unitary(2, &id().map(|x| complex(&x)), &mut j).unwrap();
                    let mut trace = [Complex::new(-99.0, 77.0); 258];
                    ricemath_diamond::choi_output_trace(2, 2, &j, &mut trace).unwrap();
                    buffer!(complex, $ct, trace.map(|x| complex_of(&x)), 0; 2, 2, j.map(|x| complex_of(&x)).as_ptr(), 16);
                }
                #[test]
                fn exact_matrix_values() {
                    let neg = [c(-3.0, 0.0)];
                    check!(T; $tn, T::from_f64(3.0), 1, neg.as_ptr(), 1);
                    check!(T; $on, T::from_f64(3.0), 1, neg.as_ptr(), 1);
                    check!(T; $hs, T::HALF, 1, 0.5, id().as_ptr(), 1, id().as_ptr(), 1);
                    let mut j = [c(0.0, 0.0); 16];
                    for i in [0, 3, 12, 15] { j[i] = c(1.0, 0.0); }
                    buffer!(complex, $cu, j, 0; 2, id().as_ptr(), 4);
                    buffer!(complex, $ct, id(), 0; 2, 2, j.as_ptr(), 16);
                }
                #[test]
                fn matrix_errors() {
                    let bad = [c(1.0, 0.0), c(1.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)];
                    let neg = [c(-1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)];
                    check!(@bad T; 257, $tn, 0, a().as_ptr(), 4);
                    check!(@bad T; 513, $tn, 2, bad.as_ptr(), 4);
                    buffer!(real, $ev, [marker!(real); 1], 1025; 2, a().as_ptr(), 4);
                    buffer!(complex, $sqrt, [marker!(complex); 4], 513; 2, neg.as_ptr(), 4);
                    buffer!(complex, $sqrt, [marker!(complex); 3], 1025; 2, a().as_ptr(), 4);
                    check!(@bad T; 513, $hs, 2, -0.1, id().as_ptr(), 4, id().as_ptr(), 4);
                    check!(@bad T; 769, $hs, 2, 0.3, bad.as_ptr(), 4, id().as_ptr(), 4);
                    buffer!(complex, $cu, [marker!(complex); 16], 257; 5, id().as_ptr(), 4);
                    for (di, dout, len, code) in [(2, 2, 0, 769), (2, 2, 257, 769), (0, 2, 4, 257), (2, 17, 4, 513), (4, 5, 4, 513)] {
                        buffer!(complex, $ck, [marker!(complex); 16], code; di, dout, id().as_ptr(), len);
                    }
                    buffer!(complex, $ct, [marker!(complex); 4], 769; 2, 2, [c(0.0, 0.0); 16].as_ptr(), 15);
                    let (mut values, mut vectors) = ([marker!(real); 2], [marker!(complex); 3]);
                    // SAFETY: all arrays are valid; insufficient vector capacity must fail before writes.
                    assert_eq!(unsafe { $eig(2, a().as_ptr(), 4, values.as_mut_ptr(), 2, vectors.as_mut_ptr(), 3, core::ptr::null_mut()) }, 1537);
                    assert_eq!(output_bits!(real, values), output_bits!(real, [marker!(real); 2]));
                    assert_eq!(output_bits!(complex, vectors), output_bits!(complex, [marker!(complex); 3]));
                }
                #[test]
                fn matrix_nulls_and_details() {
                    let (mut values, mut vectors) = ([marker!(real); 2], [marker!(complex); 4]);
                    for with_detail in [false, true] {
                        let mut detail = junk();
                        let dp = if with_detail { &raw mut detail } else { core::ptr::null_mut() };
                        for len in [0, 2] {
                            // SAFETY: null output is rejected before any access.
                            assert_eq!(unsafe { $ev(2, a().as_ptr(), 4, core::ptr::null_mut(), len, dp) }, 1027);
                            if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (1027, 0, "values", "the pointer is null")); }
                        }
                        // SAFETY: null vectors are rejected before any output access.
                        assert_eq!(unsafe { $eig(2, a().as_ptr(), 4, values.as_mut_ptr(), 2, core::ptr::null_mut(), 4, dp) }, 1539);
                        // SAFETY: null output is rejected before any access.
                        assert_eq!(unsafe { $cu(2, id().as_ptr(), 4, core::ptr::null_mut(), 16, dp) }, 1027);
                        // SAFETY: null output is rejected before any access.
                        assert_eq!(unsafe { $tn(2, a().as_ptr(), 4, core::ptr::null_mut(), dp) }, 1027);
                        // SAFETY: valid storage; short values must be rejected without writes.
                        assert_eq!(unsafe { $ev(2, a().as_ptr(), 4, values.as_mut_ptr(), 1, dp) }, 1025);
                        if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (1025, 0, "values", "is too short")); }
                        let neg = [c(-1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)];
                        // SAFETY: arrays are valid and distinct; negative eigenvalue must preserve output.
                        assert_eq!(unsafe { $sqrt(2, neg.as_ptr(), 4, vectors.as_mut_ptr(), 4, dp) }, 513);
                        if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (513, 0, "a", "has a negative eigenvalue")); }
                        // SAFETY: oversized input is rejected before reads.
                        assert_eq!(unsafe { $ck(2, 2, id().as_ptr(), 257, vectors.as_mut_ptr(), 4, dp) }, 769);
                        if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (769, 0, "kraus", "has more than 256 entries")); }
                    }
                    assert_eq!(output_bits!(real, values), output_bits!(real, [marker!(real); 2]));
                    assert_eq!(output_bits!(complex, vectors), output_bits!(complex, [marker!(complex); 4]));
                }
            }
        };
    }
    matrix_cases!(matrix_double; f64, rm_diamond_hermitian_eigenvalues, rm_diamond_hermitian_eigen, rm_diamond_psd_sqrt, rm_diamond_trace_norm, rm_diamond_operator_norm, rm_diamond_helstrom_success, rm_diamond_choi_from_kraus, rm_diamond_choi_of_unitary, rm_diamond_choi_output_trace);
    matrix_cases!(matrix_single; f32, rm_diamond_hermitian_eigenvalues_f32, rm_diamond_hermitian_eigen_f32, rm_diamond_psd_sqrt_f32, rm_diamond_trace_norm_f32, rm_diamond_operator_norm_f32, rm_diamond_helstrom_success_f32, rm_diamond_choi_from_kraus_f32, rm_diamond_choi_of_unitary_f32, rm_diamond_choi_output_trace_f32);
    macro_rules! bound_check {
        ($f:ident, $code:expr, $expected:expr; $($arg:expr),*) => {{
            let expected = $expected;
            let mut out = RmDiamondBounds { lower: T::from_f64(-99.0), upper: T::from_f64(77.0) };
            // SAFETY: inputs live through the call; oversized inputs are rejected before reads.
            let code = unsafe { $f($($arg,)* &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, $code);
            assert_eq!([out.lower.to_bits(), out.upper.to_bits()], [expected.lower.to_bits(), expected.upper.to_bits()]);
        }};
    }
    macro_rules! bounds_cases {
        ($module:ident; $t:ty, $bounds:ident, $distance:ident, $at:ident, $product:ident, $twirl:ident, $fidelity:ident) => {
            mod $module {
                use super::*;
                type T = $t;
                fn c(re: T) -> RmDiamondComplex<T> { RmDiamondComplex { re, im: T::ZERO } }
                fn channels() -> ([Complex<T>; 16], [Complex<T>; 16]) {
                    let (one, zero) = (Complex::one(), Complex::zero());
                    let h = Float::sqrt(T::HALF);
                    let mut j1 = [zero; 16];
                    let mut jt = [zero; 16];
                    ricemath_diamond::choi_of_unitary(2, &[one, zero, zero, one], &mut j1).unwrap();
                    ricemath_diamond::choi_of_unitary(2, &[one, zero, zero, Complex::new(h, h)], &mut jt).unwrap();
                    (j1, jt)
                }
                #[test]
                fn bounds_witness_twirl_core_bits() {
                    let (j1, jt) = channels();
                    let j = core::array::from_fn::<_, 16, _>(|i| j1[i] - jt[i]);
                    let (a, b, diff) = (j1.map(|x| complex_of(&x)), jt.map(|x| complex_of(&x)), j.map(|x| complex_of(&x)));
                    bound_check!($bounds, 0, bounds_of(&ricemath_diamond::diamond_bounds(2, 2, &j).unwrap()); 2, 2, diff.as_ptr(), 16);
                    bound_check!($distance, 0, bounds_of(&ricemath_diamond::diamond_distance_bounds(2, 2, &j1, &jt).unwrap()); 2, 2, a.as_ptr(), 16, b.as_ptr(), 16);
                    for sigma in [[c(0.5), c(0.0), c(0.0), c(0.5)], [c(1.0), c(0.0), c(0.0), c(0.0)]] {
                        check!(T; $at, ricemath_diamond::diamond_lower_at(2, 2, &j, &sigma.map(|x| complex(&x))).unwrap(), 2, 2, diff.as_ptr(), 16, sigma.as_ptr(), 4);
                    }
                    let ket = [c(1.0), c(0.0)];
                    check!(T; $product, ricemath_diamond::diamond_lower_product(2, 2, &j, &ket.map(|x| complex(&x))).unwrap(), 2, 2, diff.as_ptr(), 16, ket.as_ptr(), 2);
                    for input in [j1, jt] {
                        let data = input.map(|x| complex_of(&x));
                        let mut expected = [marker!(real); 6];
                        ricemath_diamond::pauli_twirl(1, &input, &mut expected).unwrap();
                        buffer!(real, $twirl, expected, 0; 1, data.as_ptr(), 16);
                        check!(T; $fidelity, ricemath_diamond::average_gate_fidelity(2, &input).unwrap(), 2, data.as_ptr(), 16);
                    }
                }
                #[test]
                fn bounds_witness_twirl_exact_values() {
                    let two = [c(2.0)];
                    let neg = [c(-2.0)];
                    let one = [c(1.0)];
                    bound_check!($bounds, 0, RmDiamondBounds { lower: T::TWO, upper: T::TWO }; 1, 1, two.as_ptr(), 1);
                    check!(T; $at, T::TWO, 1, 1, neg.as_ptr(), 1, one.as_ptr(), 1);
                    check!(T; $product, T::TWO, 1, 1, neg.as_ptr(), 1, one.as_ptr(), 1);
                    let (j1, _) = channels();
                    buffer!(real, $twirl, [T::ONE, T::ZERO, T::ZERO, T::ZERO], 0; 1, j1.map(|x| complex_of(&x)).as_ptr(), 16);
                    check!(T; $fidelity, T::ONE, 1, one.as_ptr(), 1);
                }
                #[test]
                fn bounds_witness_twirl_errors() {
                    let (j1, _) = channels();
                    let a = j1.map(|x| complex_of(&x));
                    for (di, dout, len, code) in [(0, 2, 16, 257), (4, 5, 16, 513), (2, 2, 15, 769), (2, 2, 257, 769)] {
                        bound_check!($bounds, code, RmDiamondBounds { lower: marker!(real), upper: T::from_f64(77.0) }; di, dout, a.as_ptr(), len);
                    }
                    let mut bad = a;
                    bad[1] = c(1.0);
                    bound_check!($distance, 1281, RmDiamondBounds { lower: marker!(real), upper: T::from_f64(77.0) }; 2, 2, a.as_ptr(), 16, bad.as_ptr(), 16);
                    let sigma = [c(0.5), c(0.0), c(0.0), c(0.4)];
                    let ket = [c(1.0); 2];
                    check!(@bad T; 1281, $at, 2, 2, a.as_ptr(), 16, sigma.as_ptr(), 4);
                    check!(@bad T; 1281, $product, 2, 2, a.as_ptr(), 16, ket.as_ptr(), 2);
                    buffer!(real, $twirl, [marker!(real); 4], 257; 3, a.as_ptr(), 16);
                    buffer!(real, $twirl, [marker!(real); 3], 1025; 1, a.as_ptr(), 16);
                    check!(@bad T; 257, $fidelity, 5, a.as_ptr(), 16);
                    bound_check!($distance, 1283, RmDiamondBounds { lower: marker!(real), upper: T::from_f64(77.0) }; 2, 2, a.as_ptr(), 16, core::ptr::null(), 16);
                    // SAFETY: null output pointers are rejected before access.
                    assert_eq!(unsafe { $twirl(1, a.as_ptr(), 16, core::ptr::null_mut(), 4, core::ptr::null_mut()) }, 1027);
                    // SAFETY: null output pointers are rejected before access.
                    assert_eq!(unsafe { $bounds(2, 2, a.as_ptr(), 16, core::ptr::null_mut(), core::ptr::null_mut()) }, 1283);
                }
                #[test]
                fn bounds_twirl_details() {
                    let (j1, _) = channels();
                    let a = j1.map(|x| complex_of(&x));
                    let mut bad = a;
                    bad[1] = c(1.0);
                    for (b, code, reason) in [(bad.as_ptr(), 1281, "must be Hermitian"), (core::ptr::null(), 1283, "the pointer is null")] {
                        for with_detail in [true, false] {
                            let mut detail = junk();
                            let dp = if with_detail { &raw mut detail } else { core::ptr::null_mut() };
                            let mut out = RmDiamondBounds { lower: marker!(real), upper: T::from_f64(77.0) };
                            // SAFETY: null input is rejected; other arrays and output storage are valid.
                            assert_eq!(unsafe { $distance(2, 2, a.as_ptr(), 16, b, 16, &raw mut out, dp) }, code);
                            assert_eq!([out.lower.to_bits(), out.upper.to_bits()], [marker!(real).to_bits(), T::from_f64(77.0).to_bits()]);
                            if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (code, 0, "j2", reason)); }
                        }
                    }
                    for with_detail in [true, false] {
                        let mut detail = junk();
                        let dp = if with_detail { &raw mut detail } else { core::ptr::null_mut() };
                        let mut out = [marker!(real); 4];
                        // SAFETY: all arrays and distinct detail storage are valid.
                        assert_eq!(unsafe { $twirl(3, a.as_ptr(), 16, out.as_mut_ptr(), 4, dp) }, 257);
                        assert_eq!(out.map(T::to_bits), [marker!(real); 4].map(T::to_bits));
                        if with_detail { assert_eq!((detail.code, detail.set, str_of(&detail.field), str_of(&detail.reason)), (257, 0, "n", "must be in 1 ..= 2")); }
                    }
                }
            }
        };
    }
    bounds_cases!(bounds_double; f64, rm_diamond_diamond_bounds, rm_diamond_diamond_distance_bounds, rm_diamond_diamond_lower_at, rm_diamond_diamond_lower_product, rm_diamond_pauli_twirl, rm_diamond_average_gate_fidelity);
    bounds_cases!(bounds_single; f32, rm_diamond_diamond_bounds_f32, rm_diamond_diamond_distance_bounds_f32, rm_diamond_diamond_lower_at_f32, rm_diamond_diamond_lower_product_f32, rm_diamond_pauli_twirl_f32, rm_diamond_average_gate_fidelity_f32);
    #[test]
    fn bounds_layout() {
        assert_eq!(size_of::<RmDiamondBounds<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDiamondBounds<f64>, lower), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondBounds<f64>, upper), 8);
        assert_eq!(size_of::<RmDiamondBounds<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDiamondBounds<f32>, lower), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondBounds<f32>, upper), 4);
    }
    #[test]
    fn codes_names_version_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["d"]), 2);
        for (name, code) in [("zz", 1), ("a", 513)] {
            let error = Error::InvalidInput { name, reason: "r" };
            assert_eq!(error_code(&error, &["d", "a"]), code);
        }
        for (code, kind) in [(0, 0), (2, 2), (769, 1)] {
            assert_eq!(rm_diamond_error_kind(code), kind);
        }
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (769, c"invalid_input"),
            (99, c"unknown"),
        ] {
            assert_eq!(
                // SAFETY: the function returns a static nul-terminated string.
                unsafe { core::ffi::CStr::from_ptr(rm_diamond_error_kind_name(code)) },
                name
            );
        }
        assert_eq!(
            // SAFETY: version returns a static nul-terminated string.
            unsafe { core::ffi::CStr::from_ptr(rm_diamond_version()) }.to_bytes(),
            ricemath_diamond::VERSION.as_bytes()
        );
        assert_eq!(size_of::<RmDiamondComplex<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, im), 8);
        assert_eq!(size_of::<RmDiamondComplex<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, im), 4);
    }
    #[test]
    fn detail_layout_fault_text() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmDiamondErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmDiamondErrorDetail, code),
                offset_of!(RmDiamondErrorDetail, set),
                offset_of!(RmDiamondErrorDetail, expected),
                offset_of!(RmDiamondErrorDetail, found),
                offset_of!(RmDiamondErrorDetail, index),
                offset_of!(RmDiamondErrorDetail, expected_value),
                offset_of!(RmDiamondErrorDetail, found_value),
                offset_of!(RmDiamondErrorDetail, field),
                offset_of!(RmDiamondErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        let nv = fault_of(
            &Error::NoValue {
                reason: "the Jacobi iteration did not converge",
            },
            &[],
        );
        let d = nv.detail();
        assert_eq!((d.code, d.set, str_of(&d.field)), (2, 0, ""));
        assert_eq!(str_of(&d.reason), "the Jacobi iteration did not converge");
        for (name, code) in [("a", 513), ("zz", 1)] {
            let d = fault_of(&Error::InvalidInput { name, reason: "r" }, &["d", "a"]).detail();
            assert_eq!((d.code, d.set, str_of(&d.field)), (code, 0, name));
        }
        for (len, want) in [(31, 31), (32, 31), (40, 31)] {
            let s = "x".repeat(len);
            let a: [c_char; 32] = text(&s);
            assert_eq!(str_of(&a).len(), want);
        }
        let s = format!("{}é{}", "x".repeat(30), "y");
        let a: [c_char; 32] = text(&s);
        assert_eq!(str_of(&a).len(), 30);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_fills_detail() {
        let mut d = junk();
        let code = finish(run(|| panic!("boom"), &[]), &raw mut d);
        assert_eq!(code, 4);
        assert_eq!(str_of(&d.reason), "the library had an internal error");
        assert_eq!(str_of(&d.field), "");
    }
    #[cfg(feature = "std")]
    #[test]
    fn threads_keep_own_structs() {
        let hs: Vec<_> = (0..4usize)
            .map(|i| {
                std::thread::spawn(move || {
                    let q = [0.0f64; 4];
                    let mut d = junk();
                    let mut out = 0.0f64;
                    let code = if i % 2 == 0 {
                        // SAFETY: valid storage owned by this thread.
                        unsafe {
                            rm_diamond_pauli_diagonal_diamond(
                                5,
                                q.as_ptr(),
                                4,
                                &raw mut out,
                                &raw mut d,
                            )
                        }
                    } else {
                        // SAFETY: valid storage owned by this thread.
                        unsafe {
                            rm_diamond_unitary_diamond_from_phases(
                                core::ptr::null(),
                                0,
                                &raw mut out,
                                &raw mut d,
                            )
                        }
                    };
                    (code, d.code, str_of(&d.field).to_owned())
                })
            })
            .collect();
        for (i, h) in hs.into_iter().enumerate() {
            let (code, dcode, field) = h.join().unwrap();
            let want = if i % 2 == 0 {
                (257, "n")
            } else {
                (259, "phases")
            };
            assert_eq!((code, dcode, field.as_str()), (want.0, want.0, want.1));
        }
    }
}
