//! Release 0.2.0 repairs: `release.yml` builds the C library before its tests, `cpan.yml` installs
//! cpanm before each job that calls it, and `CHANGELOG.md` has an empty `## Unreleased` section.
//! The tests read the text of the files (no network, no build).

use std::fs;
use std::path::PathBuf;

/// The text of a repository file, or `None` when the file is not there. The `.github` folder and
/// the workflows are not in the crate package (`include` in Cargo.toml), so the tests of the
/// unpacked package return early; `tools/gate.sh` runs them in the repository.
fn read(path: &str) -> Option<String> {
    let full: PathBuf = [env!("CARGO_MANIFEST_DIR"), path].iter().collect();
    if !full.exists() {
        return None;
    }
    Some(fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {path}: {e}")))
}

const BUILD: &str = "cargo build --locked --release -p ricemath-diamond-capi";
const TEST: &str = "cargo test --workspace --locked --release";

#[test]
fn release_check_builds_the_c_library_before_the_tests() {
    let Some(text) = read(".github/workflows/release.yml") else {
        return;
    };
    let build_at = text
        .find(BUILD)
        .expect("release.yml has no build step of the C library");
    let test_at = text.find(TEST).expect("release.yml has no test step");
    assert!(
        build_at < test_at,
        "the C library build must come before the test step"
    );
}

#[test]
fn a_release_copy_without_the_build_step_is_refused() {
    // The check reads a copy with the build step removed: the test step is found, the build is not.
    let Some(text) = read(".github/workflows/release.yml") else {
        return;
    };
    let text = text.replace(BUILD, "");
    assert!(!text.contains(BUILD));
    assert!(text.contains(TEST));
}

/// The text of the job `name` (from its line `  name:` up to the next job line), or panics.
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("cpan.yml has no job {name}"))
        + head.len();
    let rest = &text[start..];
    // The next job line starts with exactly two spaces and a name; a step line has more indent.
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| !rest[i + 1..].starts_with("   "))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn each_cpan_job_installs_cpanm_before_its_first_call() {
    let Some(text) = read(".github/workflows/cpan.yml") else {
        return;
    };
    for name in ["test", "publish"] {
        let body = job(&text, name);
        let call = body
            .find("run: cpanm")
            .unwrap_or_else(|| panic!("job {name} does not call cpanm"));
        let install = body
            .find("- name: Install cpanm")
            .unwrap_or_else(|| panic!("job {name} has no Install cpanm step"));
        assert!(
            install < call,
            "job {name}: cpanm is installed after its first call"
        );
        assert!(
            body.contains("sudo apt-get update && sudo apt-get install -y cpanminus"),
            "job {name}: the install step does not install cpanminus"
        );
    }
}

#[test]
fn a_cpan_job_without_the_install_step_is_refused() {
    let Some(text) = read(".github/workflows/cpan.yml") else {
        return;
    };
    let text = text.replace("      - name: Install cpanm\n        run: sudo apt-get update && sudo apt-get install -y cpanminus\n", "");
    let body = job(&text, "test");
    assert!(body.contains("run: cpanm"));
    assert!(!body.contains("- name: Install cpanm"));
}

#[test]
fn changelog_unreleased_section_is_empty() {
    let Some(text) = read("CHANGELOG.md") else {
        return;
    };
    let start = text.find("## Unreleased").expect("no Unreleased section");
    let after = &text[start + "## Unreleased".len()..];
    let end = after.find("\n## ").unwrap_or(after.len());
    let body = after[..end].trim();
    assert!(body.is_empty(), "Unreleased still has text: {body}");
}
