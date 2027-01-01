//! The uncertainty marks for the thirteen functions of the third group.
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
        ("pauli", "pauli_diagonal_diamond"),
        ("pauli", "qubit_ptm_diamond"),
        ("pauli", "weyl_channel_choi"),
        ("pauli", "weyl_channel_diamond"),
        ("twirl", "average_gate_fidelity"),
        ("twirl", "pauli_transfer_matrix"),
        ("twirl", "pauli_twirl"),
        ("twirl", "process_fidelity"),
        ("twirl", "unitarity"),
        ("unitary", "unitary_diamond_from_phases"),
        ("unitary", "unitary_diamond_qubit"),
        ("witness", "diamond_lower_at"),
        ("witness", "diamond_lower_product"),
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
