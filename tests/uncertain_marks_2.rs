//! The uncertainty marks for the thirteen functions of the second group.
#![cfg(test)]

#[cfg(test)]
mod common;

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("number-form lists are not in the unpacked package");
        return;
    }
    for (module, name) in [
        ("bounds", "diamond_bounds"),
        ("bounds", "diamond_distance_bounds"),
        ("choi", "choi_from_kraus"),
        ("choi", "choi_of_unitary"),
        ("choi", "choi_output_trace"),
        ("discrim", "unitary_diamond_copies_from_phases"),
        ("eigen", "hermitian_eigen"),
        ("eigen", "hermitian_eigenvalues"),
        ("eigen", "psd_sqrt"),
        ("norms", "operator_norm"),
        ("norms", "state_fidelity"),
        ("norms", "trace_norm"),
        ("pauli", "pauli_channel_diamond"),
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason_column = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|s| s == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("missing {module}::{name}"));
        let reason = row.split('\t').nth(reason_column).unwrap();
        assert!(
            !reason.contains("to do"),
            "unresolved {module}::{name}: {reason}"
        );
    }
}
