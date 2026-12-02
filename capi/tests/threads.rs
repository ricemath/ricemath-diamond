//! Concurrent calls reproduce the codes and bits of serial calls without shared storage.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_diamond_capi::{self as c, RmDiamondBounds, RmDiamondComplex as Z};

type Answer = (i32, Vec<u64>);
type Call = (i32, fn() -> Answer);
macro_rules! real {
    ($f:path, ($($a:expr),*)) => {{
        let mut out = -12345.25;
        // SAFETY: inputs are live aligned slices and out is a separate writable scalar.
        let code = unsafe { $f($($a,)* &mut out, null_mut()) };
        (code, vec![out.to_bits()])
    }};
}
fn phases(p: &[f64]) -> Answer {
    real!(
        c::rm_diamond_unitary_diamond_from_phases,
        (p.as_ptr(), p.len())
    )
}
fn flat(z: &[Z<f64>]) -> Vec<u64> {
    z.iter()
        .flat_map(|v| [v.re.to_bits(), v.im.to_bits()])
        .collect()
}
#[test]
fn concurrent_calls_match_serial_bits() {
    let calls: [Call; 12] = [
        (0, || phases(&[0.0, 0.5])),
        (0, || phases(&[-1.0, 1.5])),
        (0, || phases(&[0.0, 2.1, 4.2])),
        (0, || {
            let p = [0.0_f32, 0.5];
            let mut out = -12345.25_f32;
            // SAFETY: p is readable for two entries and out is a distinct writable scalar.
            let code = unsafe {
                c::rm_diamond_unitary_diamond_from_phases_f32(
                    p.as_ptr(),
                    p.len(),
                    &mut out,
                    null_mut(),
                )
            };
            (code, vec![u64::from(out.to_bits())])
        }),
        (0, || {
            let a = [
                Z { re: 2.0, im: 0.0 },
                Z { re: 0.0, im: -1.0 },
                Z { re: 0.0, im: 1.0 },
                Z { re: 2.0, im: 0.0 },
            ];
            let mut values = [-12345.25_f64; 2];
            let mut vectors = [Z {
                re: -12345.25,
                im: -12345.25,
            }; 4];
            // SAFETY: a, values and vectors are separate arrays with the declared capacities.
            let code = unsafe {
                c::rm_diamond_hermitian_eigen(
                    2,
                    a.as_ptr(),
                    a.len(),
                    values.as_mut_ptr(),
                    values.len(),
                    vectors.as_mut_ptr(),
                    vectors.len(),
                    null_mut(),
                )
            };
            let mut bits: Vec<_> = values.iter().map(|v| v.to_bits()).collect();
            bits.extend(flat(&vectors));
            (code, bits)
        }),
        (0, || {
            let t = core::f64::consts::FRAC_PI_4;
            let u = [
                Z { re: 1.0, im: 0.0 },
                Z { re: 0.0, im: 0.0 },
                Z { re: 0.0, im: 0.0 },
                Z {
                    re: t.cos(),
                    im: t.sin(),
                },
            ];
            let mut out = [Z {
                re: -12345.25,
                im: -12345.25,
            }; 16];
            // SAFETY: u and out are distinct arrays of the stated lengths.
            let code = unsafe {
                c::rm_diamond_choi_of_unitary(
                    2,
                    u.as_ptr(),
                    u.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    null_mut(),
                )
            };
            (code, flat(&out))
        }),
        (0, || {
            let j = [Z { re: 2.0, im: 0.0 }];
            let mut out = RmDiamondBounds {
                lower: -12345.25_f64,
                upper: -12345.25,
            };
            // SAFETY: j has one entry; out is a distinct writable bounds object.
            let code = unsafe {
                c::rm_diamond_diamond_bounds(1, 1, j.as_ptr(), j.len(), &mut out, null_mut())
            };
            (code, vec![out.lower.to_bits(), out.upper.to_bits()])
        }),
        (257, || {
            real!(c::rm_diamond_depolarizing_diamond, (17, 0.0, 0.5))
        }),
        (257, || {
            real!(
                c::rm_diamond_unitary_discrimination_from_phases,
                (1.5, [0.0, 0.5].as_ptr(), 2)
            )
        }),
        (513, || {
            let a = [
                Z { re: -1.0, im: 0.0 },
                Z { re: 0.0, im: 0.0 },
                Z { re: 0.0, im: 0.0 },
                Z { re: 1.0, im: 0.0 },
            ];
            let mut out = [Z {
                re: -12345.25,
                im: -12345.25,
            }; 4];
            // SAFETY: a and out are distinct four-entry arrays.
            let code = unsafe {
                c::rm_diamond_psd_sqrt(
                    2,
                    a.as_ptr(),
                    a.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    null_mut(),
                )
            };
            (code, flat(&out))
        }),
        (513, || {
            real!(
                c::rm_diamond_trace_norm,
                (1, [Z { re: 0.0, im: 0.0 }; 257].as_ptr(), 257)
            )
        }),
        (1027, || {
            let a = [Z { re: 1.0, im: 0.0 }];
            // SAFETY: a is readable; the null output is rejected before any output access.
            let code =
                unsafe { c::rm_diamond_trace_norm(1, a.as_ptr(), a.len(), null_mut(), null_mut()) };
            (code, Vec::new())
        }),
    ];
    let serial: Vec<_> = calls
        .iter()
        .map(|(code, call)| {
            let result = call();
            assert_eq!(result.0, *code);
            result
        })
        .collect();
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (calls, serial) = (&calls, &serial);
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..calls.len() {
                        let i = (start + offset) % calls.len();
                        assert_eq!((calls[i].1)(), serial[i], "call {i}");
                    }
                }
            });
        }
    });
}
