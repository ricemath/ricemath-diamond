//! Runnable README and guide examples, with link and guide coverage checks.

#[cfg(test)]
mod common;

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_diamond::Error> {
    use ricemath_diamond::{unitary_diamond_from_phases, unitary_discrimination_from_phases};
    // Compare the identity channel with a T gate.
    let phases = [0.0_f64, core::f64::consts::FRAC_PI_4];
    let distance = unitary_diamond_from_phases(&phases)?;
    let success = unitary_discrimination_from_phases(0.5, &phases)?;
    // Distance is the full diamond norm; the prior is an equal probability.
    let half_distance = distance / 2.0;
    assert!((0.0..=1.0).contains(&half_distance));
    assert!((success - (0.5 + half_distance * 0.5)).abs() < 1e-15);
    Ok::<(), ricemath_diamond::Error>(())
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given the README, when Rust blocks change, then their compiled copies must match.
    let readme = include_str!("../README.md");
    let tests: String = include_str!("doc_examples.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1, "add one runnable test for each Rust block");
    for block in blocks {
        let body: String = block
            .split("```")
            .next()
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        assert!(
            tests.contains(&body),
            "README example differs from its test"
        );
    }
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when the index is read, then each function has one row.
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, names)) = statement.split_once("::{") {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    let row = format!("| `{name}` |");
                    assert_eq!(readme.matches(&row).count(), 1, "index entry for {name}");
                }
            }
        }
    }
}

#[test]
fn guide_pages_have_required_sections_and_matching_rust_tests() {
    // Given a guide, when its Rust block changes, then its runnable test must match.
    let pages = [
        include_str!("../docs/guide/unitary-channel-diamond-distance.md"),
        include_str!("../docs/guide/pauli-depolarizing-diamond-distance.md"),
        include_str!("../docs/guide/choi-matrix-from-kraus-operators.md"),
        include_str!("../docs/guide/diamond-norm-bounds-from-choi-matrix.md"),
        include_str!("../docs/guide/hermitian-eigenvalues-and-matrix-norms.md"),
        include_str!("../docs/guide/helstrom-state-and-channel-discrimination.md"),
        include_str!("../docs/guide/pauli-twirl-and-average-gate-fidelity.md"),
    ];
    let tests: String = include_str!("doc_examples.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for page in pages {
        assert!(page.lines().count() <= 70);
        for section in [
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "missing {section}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "each guide needs one complete example");
        for block in blocks {
            let body: String = block
                .split("```")
                .next()
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            assert!(tests.contains(&body), "guide example differs from its test");
        }
    }
}

#[test]
fn unitary_channel_diamond_distance_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, unitary_diamond_from_phases, unitary_diamond_qubit};
    use std::io::Write;
    // Eigenphases of U^dagger V, in radians: identity versus Pauli Z.
    let phases = [0.0_f64, core::f64::consts::PI];
    let distance = unitary_diamond_from_phases(&phases)?;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let z = [one, zero, zero, -one];
    let matrix_distance = unitary_diamond_qubit(&identity, &z)?;
    assert!((distance - matrix_distance).abs() <= f64::EPSILON);
    writeln!(std::io::stdout(), "Full diamond distance: {distance}")?;
    Ok(())
}

#[test]
fn pauli_depolarizing_diamond_distance_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{depolarizing_diamond, pauli_channel_diamond};
    use std::io::Write;
    // Dimensionless Pauli probabilities in I, X, Y, Z order; one qubit.
    let identity = [1.0_f64, 0.0, 0.0, 0.0];
    let bit_flip = [0.0, 1.0, 0.0, 0.0];
    let distance = pauli_channel_diamond(1, &identity, &bit_flip)?;
    // Dimension count 2; dimensionless depolarizing strengths.
    let depolarizing = depolarizing_diamond(2, 0.0_f64, 1.0)?;
    assert!((0.0..=2.0).contains(&distance));
    writeln!(
        std::io::stdout(),
        "Pauli: {distance}; depolarizing: {depolarizing}"
    )?;
    Ok(())
}

#[test]
fn choi_matrix_from_kraus_operators_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, choi_from_kraus, choi_of_unitary, choi_output_trace};
    use std::io::Write;
    // One dimensionless 2 by 2 Kraus operator: the identity channel.
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let kraus = [one, zero, zero, one];
    let mut choi = [zero; 16];
    choi_from_kraus(2, 2, &kraus, &mut choi)?;
    let mut unitary_choi = [zero; 16];
    choi_of_unitary(2, &kraus, &mut unitary_choi)?;
    assert!(
        choi.iter()
            .zip(unitary_choi)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    let mut output_trace = [zero; 4];
    choi_output_trace(2, 2, &choi, &mut output_trace)?;
    assert!(
        output_trace
            .iter()
            .zip(kraus)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    writeln!(
        std::io::stdout(),
        "Choi: {choi:?}; output trace: {output_trace:?}"
    )?;
    Ok(())
}

#[test]
fn diamond_norm_bounds_from_choi_matrix_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, choi_of_unitary, diamond_bounds, diamond_distance_bounds};
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let x = [zero, one, one, zero];
    // Dimensionless, input-first Choi matrices for two qubit channels.
    let mut j_identity = [zero; 16];
    let mut j_x = [zero; 16];
    choi_of_unitary(2, &identity, &mut j_identity)?;
    choi_of_unitary(2, &x, &mut j_x)?;
    let norm = diamond_bounds(2, 2, &j_identity)?;
    let distance = diamond_distance_bounds(2, 2, &j_identity, &j_x)?;
    assert!(norm.lower <= norm.upper);
    assert!(distance.lower <= distance.upper);
    writeln!(std::io::stdout(), "Norm: {norm:?}; distance: {distance:?}")?;
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve_inside_repository() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when links are followed, then each target exists in this repo.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let parent = page.parent().ok_or("page has no parent")?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().ok_or("unclosed link")?;
            let path = target.split('#').next().ok_or("missing link path")?;
            let resolved = parent.join(path).canonicalize()?;
            assert!(resolved.starts_with(&root), "outside repository: {target}");
        }
    }
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks_and_questions() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then each has a page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = include_str!("../README.md");
    let tasks = readme
        .split("## Install")
        .next()
        .ok_or("missing task groups")?;
    for link in tasks.split("](docs/guide/").skip(1) {
        let target = link.split(')').next().ok_or("unclosed task link")?;
        if target != "index.md" {
            assert!(index.contains(target), "task missing from index: {target}");
            assert!(root.join("docs/guide").join(target).is_file());
        }
    }
    let questions = index
        .split("## Which function do I need?")
        .nth(1)
        .ok_or("missing question map")?;
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, names)) = statement.split_once("::{") {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    assert!(
                        questions.contains(&format!("`{name}`")),
                        "missing function: {name}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn hermitian_eigenvalues_and_matrix_norms_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{
        Complex, hermitian_eigen, hermitian_eigenvalues, operator_norm, psd_sqrt, trace_norm,
    };
    use std::io::Write;
    let zero = Complex::<f64>::zero();
    let a = [Complex::real(1.0), zero, zero, Complex::real(4.0)];
    let mut values = [0.0; 2];
    let mut spectrum = [0.0; 2];
    let mut vectors = [zero; 4];
    let mut root = [zero; 4];
    hermitian_eigen(2, &a, &mut values, &mut vectors)?;
    hermitian_eigenvalues(2, &a, &mut spectrum)?;
    psd_sqrt(2, &a, &mut root)?;
    let trace = trace_norm(2, &a)?;
    let operator = operator_norm(2, &a)?;
    assert!(
        values
            .iter()
            .zip(spectrum)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    assert!(trace >= operator);
    assert!(
        root.iter()
            .zip([1.0, 0.0, 0.0, 2.0])
            .all(|(a, b)| (*a - Complex::real(b)).abs() <= f64::EPSILON)
    );
    writeln!(
        std::io::stdout(),
        "Eigenvalues: {values:?}; trace norm: {trace}; operator norm: {operator}"
    )?;
    Ok(())
}

#[test]
fn helstrom_state_and_channel_discrimination_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{
        Complex, helstrom_success, unitary_discrimination_from_phases, unitary_discrimination_qubit,
    };
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let rho = [one, zero, zero, zero];
    let sigma = [zero, zero, zero, one];
    let prior = 0.5_f64;
    let states = helstrom_success(2, prior, &rho, &sigma)?;
    let identity = [one, zero, zero, one];
    let z = [one, zero, zero, -one];
    let channels = unitary_discrimination_qubit(prior, &identity, &z)?;
    let phases = [0.0, core::f64::consts::PI];
    let from_phases = unitary_discrimination_from_phases(prior, &phases)?;
    assert!((states - 1.0).abs() <= f64::EPSILON);
    assert!((channels - from_phases).abs() <= f64::EPSILON);
    assert!((channels - 1.0).abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "State success: {states}; channel success: {channels}"
    )?;
    Ok(())
}

#[test]
fn pauli_twirl_and_average_gate_fidelity_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary, pauli_twirl};
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let mut j = [zero; 16];
    choi_of_unitary(2, &identity, &mut j)?;
    let mut probabilities = [0.0_f64; 4];
    pauli_twirl(1, &j, &mut probabilities)?;
    let fidelity = average_gate_fidelity(2, &j)?;
    assert!(
        probabilities
            .iter()
            .zip([1.0, 0.0, 0.0, 0.0])
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    assert!((fidelity - 1.0).abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "Pauli probabilities: {probabilities:?}; average fidelity: {fidelity}"
    )?;
    Ok(())
}
