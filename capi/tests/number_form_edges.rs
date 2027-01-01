//! Coverage and failure boundaries for the C number forms.

use core::ptr::{null, null_mut};
use ricemath_diamond_capi::{self as c, RmRatio};
use std::{fs, path::Path};

#[test]
fn each_index_form_has_an_export_or_a_documented_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_diamond.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let name = cells[1];
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if cells[column] == "-" {
                continue;
            }
            let export = format!("rm_diamond_{name}{suffix}(");
            let reason = format!("| `{name}` | `{suffix}` |");
            assert!(
                header.contains(&export) || page.contains(&reason),
                "missing {export}"
            );
        }
    }
}

#[test]
fn rounded_forms_refuse_unrepresentable_integers_and_zero_denominators() {
    let marker = 123.0_f64;
    let mut out = marker;
    let big = (1_i64 << 53) + 1;
    // SAFETY: out is writable; detail is null.
    let status =
        unsafe { c::rm_diamond_depolarizing_diamond_i64(2, big, 0, &raw mut out, null_mut()) };
    assert_eq!(status, 513);
    assert_eq!(out.to_bits(), marker.to_bits());
    for ratio in [
        RmRatio { num: big, den: 1 },
        RmRatio { num: 1, den: 0 },
        RmRatio { num: -big, den: -1 },
    ] {
        // SAFETY: out is writable; detail is null.
        let status = unsafe {
            c::rm_diamond_depolarizing_diamond_ratio(
                2,
                ratio,
                RmRatio { num: 0, den: 1 },
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(status, 513);
        assert_eq!(out.to_bits(), marker.to_bits());
    }
}

#[test]
fn list_conversion_checks_each_entry_and_bounds_before_reading() {
    let mut out = 123.0_f64;
    let values = [0_i64, (1_i64 << 53) + 1, 0, 0];
    // SAFETY: input and output storage have the declared lengths.
    let status = unsafe {
        c::rm_diamond_pauli_diagonal_diamond_i64(
            1,
            values.as_ptr(),
            values.len(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 513);
    assert_eq!(out.to_bits(), 123.0_f64.to_bits());
    // SAFETY: length exceeds the limit and is rejected before dereferencing input.
    let status = unsafe {
        c::rm_diamond_pauli_diagonal_diamond_i64(1, values.as_ptr(), 257, &raw mut out, null_mut())
    };
    assert_eq!(status, 513);
    // SAFETY: null is explicitly rejected before reading, including for length zero.
    let status =
        unsafe { c::rm_diamond_pauli_diagonal_diamond_i64(1, null(), 0, &raw mut out, null_mut()) };
    assert_eq!(status, 515);
}

#[test]
fn single_precision_rejects_input_above_its_range() {
    let mut out = 123.0_f32;
    let values = [f32::INFINITY, 0.0, 0.0, 0.0];
    // SAFETY: arrays and output are valid for their declared lengths.
    let status = unsafe {
        c::rm_diamond_pauli_diagonal_diamond_f32(
            1,
            values.as_ptr(),
            values.len(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_ne!(status, 0);
    assert_eq!(out.to_bits(), 123.0_f32.to_bits());
}

#[test]
fn representable_ratio_with_positive_two_to_the_63_is_accepted() {
    let phases = [RmRatio {
        num: i64::MIN,
        den: -1,
    }];
    let mut out = 123.0_f64;
    // SAFETY: input and output storage are valid for the declared lengths.
    let status = unsafe {
        c::rm_diamond_unitary_diamond_from_phases_ratio(
            phases.as_ptr(),
            1,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn a_zero_denominator_in_a_list_does_not_write_output() {
    let ratios = [RmRatio { num: 0, den: 1 }, RmRatio { num: 1, den: 0 }];
    let mut out = 123.0_f64;
    // SAFETY: input and output storage are valid for the declared lengths.
    let status = unsafe {
        c::rm_diamond_unitary_diamond_from_phases_ratio(
            ratios.as_ptr(),
            ratios.len(),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 257);
    assert_eq!(out.to_bits(), 123.0_f64.to_bits());
}

#[test]
fn each_c_page_has_one_number_types_section() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for path in ["docs/c-api.md", "capi/README.md"] {
        let page = fs::read_to_string(root.join(path)).unwrap();
        assert_eq!(
            page.lines()
                .filter(|line| *line == "## Number types")
                .count(),
            1,
            "{path} must explain all number forms in one section"
        );
    }
}
