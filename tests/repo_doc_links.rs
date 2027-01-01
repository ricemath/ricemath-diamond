//! Repository checks: documentation links resolve and function pages have plain words. Some targets are not
//! in the crates.io package, so this test is left out of it (`Cargo.toml` `include`) and runs in
//! `tools/gate.sh`.

#[cfg(test)]
mod common;

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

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
            let base = "https://github.com/ricemath/ricemath-diamond/blob/main/";
            if target.starts_with('#')
                || (target.starts_with("https://") && !target.starts_with(base))
            {
                continue;
            }
            let target = target.strip_prefix(base).unwrap_or(target);
            let path = target.split('#').next().ok_or("missing link path")?;
            let parent = if page == root.join("README.md") {
                root.as_path()
            } else {
                parent
            };
            let resolved = parent.join(path).canonicalize()?;
            assert!(resolved.starts_with(&root), "outside repository: {target}");
        }
    }
    Ok(())
}

#[test]
fn assigned_function_texts_are_short_distinct_paragraphs() {
    // Given the assigned function page, when its paragraphs are read, then each has
    // a distinct short explanation followed by a practical use.
    let page = include_str!("../docs/pages/plain-words/part-1.md");
    let expected = BTreeSet::from([
        "unitary_diamond_copies_from_phases",
        "unitary_discrimination_copies_from_phases",
        "copies_for_perfect_discrimination",
        "pauli_channel_discrimination",
        "depolarizing_discrimination",
        "qubit_ptm_discrimination",
        "schatten_norm",
        "state_fidelity",
        "weyl_channel_diamond",
        "dephasing_diamond",
        "weyl_channel_choi",
        "pauli_transfer_matrix",
        "process_fidelity",
        "unitarity",
    ]);
    let mut names = BTreeSet::new();
    let mut paragraphs = BTreeSet::new();
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').expect("function heading");
        assert!(names.insert(name), "duplicate function: {name}");
        let text = body
            .trim()
            .strip_prefix("**In plain words:** ")
            .expect("plain words label");
        assert!(paragraphs.insert(text), "duplicate paragraph: {name}");
        assert!(!text.contains("\n\n"), "one paragraph: {name}");
        assert!(text.split_whitespace().count() <= 45, "word limit: {name}");
        let sentences: Vec<_> = text.split('.').filter(|s| !s.trim().is_empty()).collect();
        assert!((2..=3).contains(&sentences.len()), "sentence count: {name}");
        assert!(
            [
                "Tells ", "Gives ", "Finds ", "Counts ", "Answers ", "Builds "
            ]
            .iter()
            .any(|verb| text.starts_with(verb))
        );
        assert!(text.contains(". Use it "), "practical use: {name}");
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || c.is_ascii_whitespace() || ",.-'".contains(c)),
            "plain prose: {name}"
        );
    }
    assert_eq!(names, expected);
}

#[test]
fn gate_part_runs_checker_and_its_fault_detection_self_tests() {
    // Given the new gate part, when it runs alone, then the supplied checker checks
    // missing, empty, copied and repeated texts and accepts the repository pages.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("bash")
        .args([
            "-eu",
            "-c",
            "step() { printf '%s\\n' \"$*\"; }; . tools/gate.d/96-plain-words.sh",
        ])
        .current_dir(root)
        .output()
        .expect("run plain words gate part");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("check_plain_words: ok,"));
}
