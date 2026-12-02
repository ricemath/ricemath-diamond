//! Stateless C interface with no allocation.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_diamond::{Complex, Error, Float};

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
    inputs
        .iter()
        .position(|s| *s == name)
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
enum Fail {
    Core(Error),
    At(i32, &'static str),
}
impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
fn run(f: impl FnOnce() -> Result<(), Fail>, inputs: &[&str]) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_DIAMOND_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(()) => RM_DIAMOND_OK,
        Err(Fail::Core(e)) => error_code(&e, inputs),
        Err(Fail::At(kind, name)) => at(kind, name, inputs),
    }
}
macro_rules! ty {
    (size, $t:ty) => { usize }; (real, $t:ty) => { $t };
    (in_real, $t:ty) => { *const $t }; (out_real, $t:ty) => { *mut $t };
    (in_complex, $t:ty) => { *const RmDiamondComplex<$t> };
}
macro_rules! is_null {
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($a: ty!($kind, $t)),*) -> i32 {
            let names = &[$(stringify!($a)),*];
            $(if is_null!($kind, $a) { return at(RM_DIAMOND_NULL_POINTER, stringify!($a), names); })*
            // SAFETY: nulls were checked; caller guarantees valid input and output storage.
            run(|| unsafe { crate::$adapter($($a),*) }, names)
        }
    };
}
unsafe fn copy_complex<T: Float>(
    p: *const RmDiamondComplex<T>,
    len: usize,
    name: &'static str,
) -> Result<[Complex<T>; RM_DIAMOND_MAX_ENTRIES], Fail> {
    if len > RM_DIAMOND_MAX_ENTRIES {
        return Err(Fail::At(RM_DIAMOND_INVALID_INPUT, name));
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
            let value = ricemath_diamond::$module::$core($($prior,)* u.get(..u_len).ok_or(Fail::At(1, "u"))?, v.get(..v_len).ok_or(Fail::At(1, "v"))?)?;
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
    let mut output = bytes.as_mut_slice();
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
                    ($t:ty, $f:ident, $expected:expr, $($arg:expr),*) => {{
                        let mut out: $t = -99.0;
                        // SAFETY: all input arrays live through the call and out is writable.
                        let code = unsafe { $f($($arg,)* &raw mut out) };
                        assert_eq!(code, 0);
                        assert_eq!(out.to_bits(), $expected.to_bits());
                    }};
                }
    macro_rules! bad {
                    ($t:ty, $code:expr, $f:ident, $($arg:expr),*) => {{
                        let mut out: $t = -99.0;
                        // SAFETY: non-null inputs name live arrays; rejected lengths are bounded before reads.
                        let code = unsafe { $f($($arg,)* &raw mut out) };
                        assert_eq!(code, $code);
                        assert_eq!(out.to_bits(), <$t>::from_f64(-99.0).to_bits());
                    }};
                }
    macro_rules! cases {
        ($module:ident, $t:ty, $diag:ident, $channel:ident, $ptm:ident, $dep:ident, $ph:ident, $unit:ident, $disc:ident, $du:ident) => {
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
                    let uc = u.map(|x| complex(&x));
                    let vc = v.map(|x| complex(&x));
                    check!(
                        T,
                        $diag,
                        ricemath_diamond::pauli::pauli_diagonal_diamond(1, &c).unwrap(),
                        1,
                        c.as_ptr(),
                        4
                    );
                    check!(
                        T,
                        $channel,
                        ricemath_diamond::pauli::pauli_channel_diamond(1, &p, &q).unwrap(),
                        1,
                        p.as_ptr(),
                        4,
                        q.as_ptr(),
                        4
                    );
                    check!(
                        T,
                        $ptm,
                        ricemath_diamond::pauli::qubit_ptm_diamond(&a, &b).unwrap(),
                        a.as_ptr(),
                        3,
                        b.as_ptr(),
                        3
                    );
                    check!(
                        T,
                        $dep,
                        ricemath_diamond::pauli::depolarizing_diamond(
                            2,
                            T::from_f64(0.1),
                            T::from_f64(0.3)
                        )
                        .unwrap(),
                        2,
                        0.1,
                        0.3
                    );
                    check!(
                        T,
                        $ph,
                        ricemath_diamond::unitary::unitary_diamond_from_phases(&phases).unwrap(),
                        phases.as_ptr(),
                        2
                    );
                    check!(
                        T,
                        $unit,
                        ricemath_diamond::unitary::unitary_diamond_qubit(&uc, &vc).unwrap(),
                        u.as_ptr(),
                        4,
                        v.as_ptr(),
                        4
                    );
                    check!(
                        T,
                        $disc,
                        ricemath_diamond::discrim::unitary_discrimination_from_phases(
                            T::from_f64(0.3),
                            &phases
                        )
                        .unwrap(),
                        0.3,
                        phases.as_ptr(),
                        2
                    );
                    check!(
                        T,
                        $du,
                        ricemath_diamond::discrim::unitary_discrimination_qubit(
                            T::from_f64(0.3),
                            &uc,
                            &vc
                        )
                        .unwrap(),
                        0.3,
                        u.as_ptr(),
                        4,
                        v.as_ptr(),
                        4
                    );
                }
                #[test]
                fn exact_values() {
                    let p: [T; 4] = [1.0, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0, 1.0, 0.0, 0.0];
                    let (u, _) = matrices();
                    check!(T, $diag, T::ONE, 1, [0.5, -0.5, 0.0, 0.0].as_ptr(), 4);
                    check!(T, $channel, T::TWO, 1, p.as_ptr(), 4, q.as_ptr(), 4);
                    check!(
                        T,
                        $ptm,
                        T::from_f64(1.5),
                        [1.0; 3].as_ptr(),
                        3,
                        [0.0; 3].as_ptr(),
                        3
                    );
                    check!(T, $disc, T::HALF, 0.5, [0.0; 2].as_ptr(), 2);
                    check!(
                        T,
                        $du,
                        T::from_f64(0.75),
                        0.75,
                        u.as_ptr(),
                        4,
                        u.as_ptr(),
                        4
                    );
                }
                #[test]
                fn errors_preserve_output() {
                    let p: [T; 4] = [1.5, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0; 4];
                    let (u, v) = matrices();
                    bad!(T, 257, $diag, 5, q.as_ptr(), 4);
                    bad!(T, 513, $diag, 1, q.as_ptr(), 3);
                    bad!(T, 513, $channel, 1, p.as_ptr(), 4, q.as_ptr(), 4);
                    bad!(T, 1025, $channel, 1, q.as_ptr(), 4, q.as_ptr(), 3);
                    bad!(T, 257, $dep, 17, 0.1, 0.3);
                    bad!(T, 513, $dep, 2, T::NAN, 0.3);
                    bad!(T, 257, $ph, q.as_ptr(), 0);
                    bad!(T, 257, $ph, [0.0; 17].as_ptr(), 17);
                    bad!(T, 257, $disc, 1.5, q.as_ptr(), 2);
                    bad!(
                        T,
                        257,
                        $unit,
                        [RmDiamondComplex { re: 1.0, im: 0.0 }; 4].as_ptr(),
                        4,
                        v.as_ptr(),
                        4
                    );
                    bad!(T, 257, $unit, u.as_ptr(), 257, v.as_ptr(), 4);
                    bad!(T, 769, $unit, u.as_ptr(), 4, v.as_ptr(), 3);
                    bad!(T, 259, $ph, core::ptr::null(), 2);
                    bad!(T, 259, $ph, core::ptr::null(), 0);
                    // SAFETY: null pointers must be rejected before any access.
                    assert_eq!(unsafe { $ph(q.as_ptr(), 2, core::ptr::null_mut()) }, 771);
                    // SAFETY: the first null pointer must be rejected before any access.
                    assert_eq!(
                        unsafe {
                            $unit(core::ptr::null(), 4, v.as_ptr(), 4, core::ptr::null_mut())
                        },
                        259
                    );
                }
            }
        };
    }
    cases!(
        double,
        f64,
        rm_diamond_pauli_diagonal_diamond,
        rm_diamond_pauli_channel_diamond,
        rm_diamond_qubit_ptm_diamond,
        rm_diamond_depolarizing_diamond,
        rm_diamond_unitary_diamond_from_phases,
        rm_diamond_unitary_diamond_qubit,
        rm_diamond_unitary_discrimination_from_phases,
        rm_diamond_unitary_discrimination_qubit
    );
    cases!(
        single,
        f32,
        rm_diamond_pauli_diagonal_diamond_f32,
        rm_diamond_pauli_channel_diamond_f32,
        rm_diamond_qubit_ptm_diamond_f32,
        rm_diamond_depolarizing_diamond_f32,
        rm_diamond_unitary_diamond_from_phases_f32,
        rm_diamond_unitary_diamond_qubit_f32,
        rm_diamond_unitary_discrimination_from_phases_f32,
        rm_diamond_unitary_discrimination_qubit_f32
    );
    #[test]
    fn codes_names_version_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["d"]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "r"
                },
                &["d", "a"]
            ),
            1
        );
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "a",
                    reason: "r"
                },
                &["d", "a"]
            ),
            513
        );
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
            // SAFETY: the function returns a static nul-terminated string.
            assert_eq!(
                unsafe { core::ffi::CStr::from_ptr(rm_diamond_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: version returns a static nul-terminated string.
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(rm_diamond_version()) }.to_bytes(),
            ricemath_diamond::VERSION.as_bytes()
        );
        assert_eq!(size_of::<RmDiamondComplex<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, im), 8);
        assert_eq!(size_of::<RmDiamondComplex<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, im), 4);
        let c = RmDiamondComplex {
            re: 1.0_f64,
            im: -2.0,
        };
        assert_eq!(complex_of(&complex(&c)), c);
    }
}
