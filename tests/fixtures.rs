//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num, nums};
use ricemath_diamond::Float;

const PLAN: [&str; 23] = [
    "average_gate_fidelity",
    "choi_from_kraus",
    "choi_of_unitary",
    "choi_output_trace",
    "depolarizing_diamond",
    "diamond_bounds",
    "diamond_distance_bounds",
    "diamond_lower_at",
    "diamond_lower_product",
    "helstrom_success",
    "hermitian_eigen",
    "hermitian_eigenvalues",
    "operator_norm",
    "pauli_channel_diamond",
    "pauli_diagonal_diamond",
    "pauli_twirl",
    "psd_sqrt",
    "qubit_ptm_diamond",
    "trace_norm",
    "unitary_diamond_from_phases",
    "unitary_diamond_qubit",
    "unitary_discrimination_from_phases",
    "unitary_discrimination_qubit",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 32.0, "{}: {r:?}", t.name);
                let top = nums(&r[o]).iter().fold(1.0_f64, |m, v| m.max(v.abs()));
                assert!(num(&r[s]) >= top, "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when `function` has a value row (or an error row when `error` is set) of `case`.
fn has_case(t: &Table, function: &str, case: &str, error: bool) -> bool {
    let (f, c, e) = (t.col("function"), t.col("case"), t.col("error"));
    t.rows
        .iter()
        .any(|r| r[f] == function && r[c] == case && (r[e] != "-") == error)
}

/// The hard cases of `PLAN.md` have rows in both files: eigenvalues of scaled (2^100 and
/// 2^-100), degenerate, nearly degenerate and zero matrices; square roots of pure and singular
/// states; unitary channels with a tiny arc, an arc near pi, phases near the wrap point and
/// large phases; qubit unitaries near each other; the discrimination with a tiny arc; bounds of
/// scaled, zero and exactly bounded (Pauli) Choi matrices; pure reference states.
#[test]
fn the_hard_cases_have_rows() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let n = &t.name;
        for case in ["scaled", "degenerate", "near", "zero", "generic"] {
            assert!(
                has_case(&t, "hermitian_eigenvalues", case, false),
                "{n} {case}"
            );
        }
        assert!(has_case(&t, "psd_sqrt", "pure", false), "{n}");
        assert!(has_case(&t, "psd_sqrt", "singular", false), "{n}");
        for case in ["tiny", "half", "wrap", "large", "equal"] {
            assert!(
                has_case(&t, "unitary_diamond_from_phases", case, false),
                "{n} {case}"
            );
        }
        assert!(has_case(&t, "unitary_diamond_qubit", "near", false), "{n}");
        assert!(
            has_case(&t, "unitary_discrimination_from_phases", "tiny", false),
            "{n}"
        );
        assert!(
            has_case(&t, "unitary_discrimination_qubit", "near", false),
            "{n}"
        );
        for case in ["scaled", "zero", "pauli", "unitary", "damping"] {
            assert!(has_case(&t, "diamond_bounds", case, false), "{n} {case}");
        }
        assert!(has_case(&t, "diamond_lower_at", "pure", false), "{n}");
        assert!(has_case(&t, "diamond_lower_at", "error", true), "{n}");
        assert!(has_case(&t, "pauli_channel_diamond", "near", false), "{n}");
        assert!(has_case(&t, "trace_norm", "scaled", false), "{n}");
    }
}
