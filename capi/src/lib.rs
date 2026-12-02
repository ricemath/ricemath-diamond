//! Stateless C interface with no allocation.
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! cases {
        ($module:ident, $t:ty, $diag:ident, $channel:ident, $ptm:ident, $dep:ident, $ph:ident, $unit:ident, $disc:ident, $du:ident) => {
            mod $module {
                use super::*;
                type T = $t;
                fn matrices() -> ([RmDiamondComplex<T>; 4], [RmDiamondComplex<T>; 4]) {
                    let z = RmDiamondComplex { re: 0.0, im: 0.0 };
                    let one = RmDiamondComplex { re: 1.0, im: 0.0 };
                    let h = Float::sqrt(0.5);
                    ([one, z, z, one], [one, z, z, RmDiamondComplex { re: h, im: h }])
                }
                macro_rules! check {
                    ($f:ident, $expected:expr, $($arg:expr),*) => {{
                        let mut out: T = -99.0;
                        // SAFETY: all input arrays live through the call and out is writable.
                        let code = unsafe { $f($($arg,)* &raw mut out) };
                        assert_eq!(code, 0);
                        assert_eq!(out.to_bits(), $expected.to_bits());
                    }};
                }
                macro_rules! bad {
                    ($code:expr, $f:ident, $($arg:expr),*) => {{
                        let mut out: T = -99.0;
                        // SAFETY: non-null inputs name live arrays; rejected lengths are bounded before reads.
                        let code = unsafe { $f($($arg,)* &raw mut out) };
                        assert_eq!(code, $code);
                        assert_eq!(out.to_bits(), (-99.0 as T).to_bits());
                    }};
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
                    check!($diag, ricemath_diamond::pauli::pauli_diagonal_diamond(1, &c).unwrap(), 1, c.as_ptr(), 4);
                    check!($channel, ricemath_diamond::pauli::pauli_channel_diamond(1, &p, &q).unwrap(), 1, p.as_ptr(), 4, q.as_ptr(), 4);
                    check!($ptm, ricemath_diamond::pauli::qubit_ptm_diamond(&a, &b).unwrap(), a.as_ptr(), 3, b.as_ptr(), 3);
                    check!($dep, ricemath_diamond::pauli::depolarizing_diamond(2, T::from_f64(0.1), T::from_f64(0.3)).unwrap(), 2, 0.1, 0.3);
                    check!($ph, ricemath_diamond::unitary::unitary_diamond_from_phases(&phases).unwrap(), phases.as_ptr(), 2);
                    check!($unit, ricemath_diamond::unitary::unitary_diamond_qubit(&uc, &vc).unwrap(), u.as_ptr(), 4, v.as_ptr(), 4);
                    check!($disc, ricemath_diamond::discrim::unitary_discrimination_from_phases(T::from_f64(0.3), &phases).unwrap(), 0.3, phases.as_ptr(), 2);
                    check!($du, ricemath_diamond::discrim::unitary_discrimination_qubit(T::from_f64(0.3), &uc, &vc).unwrap(), 0.3, u.as_ptr(), 4, v.as_ptr(), 4);
                }
                #[test]
                fn exact_values() {
                    let p: [T; 4] = [1.0, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0, 1.0, 0.0, 0.0];
                    let (u, _) = matrices();
                    check!($diag, T::ONE, 1, [0.5, -0.5, 0.0, 0.0].as_ptr(), 4);
                    check!($channel, T::TWO, 1, p.as_ptr(), 4, q.as_ptr(), 4);
                    check!($ptm, T::from_f64(1.5), [1.0; 3].as_ptr(), 3, [0.0; 3].as_ptr(), 3);
                    check!($disc, T::HALF, 0.5, [0.0; 2].as_ptr(), 2);
                    check!($du, T::from_f64(0.75), 0.75, u.as_ptr(), 4, u.as_ptr(), 4);
                }
                #[test]
                fn errors_preserve_output() {
                    let p: [T; 4] = [1.5, 0.0, 0.0, 0.0];
                    let q: [T; 4] = [0.0; 4];
                    let (u, v) = matrices();
                    bad!(257, $diag, 5, q.as_ptr(), 4);
                    bad!(513, $diag, 1, q.as_ptr(), 3);
                    bad!(513, $channel, 1, p.as_ptr(), 4, q.as_ptr(), 4);
                    bad!(1025, $channel, 1, q.as_ptr(), 4, q.as_ptr(), 3);
                    bad!(257, $dep, 17, 0.1, 0.3);
                    bad!(513, $dep, 2, T::NAN, 0.3);
                    bad!(257, $ph, q.as_ptr(), 0);
                    bad!(257, $ph, [0.0; 17].as_ptr(), 17);
                    bad!(257, $disc, 1.5, q.as_ptr(), 2);
                    bad!(257, $unit, [RmDiamondComplex { re: 1.0, im: 0.0 }; 4].as_ptr(), 4, v.as_ptr(), 4);
                    bad!(257, $unit, u.as_ptr(), 257, v.as_ptr(), 4);
                    bad!(769, $unit, u.as_ptr(), 4, v.as_ptr(), 3);
                    bad!(259, $ph, core::ptr::null(), 2);
                    bad!(259, $ph, core::ptr::null(), 0);
                    // SAFETY: null pointers must be rejected before any access.
                    assert_eq!(unsafe { $ph(q.as_ptr(), 2, core::ptr::null_mut()) }, 771);
                    // SAFETY: the first null pointer must be rejected before any access.
                    assert_eq!(unsafe { $unit(core::ptr::null(), 4, v.as_ptr(), 4, core::ptr::null_mut()) }, 259);
                }
            }
        };
    }
    cases!(double, f64, rm_diamond_pauli_diagonal_diamond, rm_diamond_pauli_channel_diamond, rm_diamond_qubit_ptm_diamond, rm_diamond_depolarizing_diamond, rm_diamond_unitary_diamond_from_phases, rm_diamond_unitary_diamond_qubit, rm_diamond_unitary_discrimination_from_phases, rm_diamond_unitary_discrimination_qubit);
    cases!(single, f32, rm_diamond_pauli_diagonal_diamond_f32, rm_diamond_pauli_channel_diamond_f32, rm_diamond_qubit_ptm_diamond_f32, rm_diamond_depolarizing_diamond_f32, rm_diamond_unitary_diamond_from_phases_f32, rm_diamond_unitary_diamond_qubit_f32, rm_diamond_unitary_discrimination_from_phases_f32, rm_diamond_unitary_discrimination_qubit_f32);
    #[test]
    fn codes_names_version_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["d"]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "zz", reason: "r" }, &["d", "a"]), 1);
        assert_eq!(error_code(&Error::InvalidInput { name: "a", reason: "r" }, &["d", "a"]), 513);
        for (code, kind) in [(0, 0), (2, 2), (769, 1)] { assert_eq!(rm_diamond_error_kind(code), kind); }
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (769, c"invalid_input"), (99, c"unknown")] {
            // SAFETY: the function returns a static nul-terminated string.
            assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_diamond_error_kind_name(code)) }, name);
        }
        // SAFETY: version returns a static nul-terminated string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_diamond_version()) }.to_bytes(), ricemath_diamond::VERSION.as_bytes());
        assert_eq!(core::mem::size_of::<RmDiamondComplex<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f64>, im), 8);
        assert_eq!(core::mem::size_of::<RmDiamondComplex<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, re), 0);
        assert_eq!(core::mem::offset_of!(RmDiamondComplex<f32>, im), 4);
        let c = RmDiamondComplex { re: 1.0_f64, im: -2.0 };
        assert_eq!(complex_of(&complex(&c)), c);
    }
}
