//! Runnable README examples and checks that the README matches the public root API.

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
    ];
    let tests: String = include_str!("doc_examples.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for page in pages {
        assert!(page.lines().count() <= 70);
        for section in ["## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(page.contains(section), "missing {section}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "each guide needs one complete example");
        for block in blocks {
            let body: String = block.split("```").next().unwrap_or_default()
                .chars().filter(|c| !c.is_whitespace()).collect();
            assert!(tests.contains(&body), "guide example differs from its test");
        }
    }
}
