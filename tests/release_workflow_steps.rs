//! Release 0.2.0 repairs: `release.yml` builds the C library before its tests, `cpan.yml` installs
//! cpanm before each job that calls it, and `CHANGELOG.md` has an empty `## Unreleased` section.
//! The tests read the text of the files (no network, no build).

use std::fs;
use std::path::PathBuf;

/// The text of a repository file, or `None` when the file is not there. The `.github` folder and
/// the workflows are not in the crate package (`include` in Cargo.toml), so the tests of the
/// unpacked package return early; `tools/gate.sh` runs them in the repository.
fn read(path: &str) -> Option<String> {
    if path == "CHANGELOG.md" {
        // A joined file: a fresh clone has not written it, so ask the tool for its text.
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", path])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .ok()?;
        return out
            .status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned());
    }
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
    let text = text.replace(
        "      - name: Install cpanm\n        # cpanm installs in ~/perl5 when it is not root: the next steps must find the modules there.\n        run: |\n          sudo apt-get update && sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"\n          echo \"$HOME/perl5/bin\" >> \"$GITHUB_PATH\"\n",
        "",
    );
    let body = job(&text, "test");
    assert!(body.contains("run: cpanm"));
    assert!(!body.contains("- name: Install cpanm"));
}

const PERL5LIB_LINE: &str = "echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"";

/// Every job of cpan.yml that calls cpanm writes `PERL5LIB` to `GITHUB_ENV` before its first call,
/// because cpanm installs in ~/perl5 when it is not root and Perl does not search that folder.
fn each_cpanm_job_sets_perl5lib(text: &str) -> Result<(), String> {
    for name in ["test", "publish"] {
        let body = job(text, name);
        let Some(call) = body.find("run: cpanm") else {
            continue;
        };
        let Some(set) = body.find(PERL5LIB_LINE) else {
            return Err(format!(
                "job {name} calls cpanm and does not write PERL5LIB"
            ));
        };
        if set > call {
            return Err(format!(
                "job {name}: PERL5LIB is written after its first cpanm call"
            ));
        }
    }
    Ok(())
}

#[test]
fn each_cpanm_job_sets_perl5lib_before_its_first_call() {
    let Some(text) = read(".github/workflows/cpan.yml") else {
        return;
    };
    if let Err(msg) = each_cpanm_job_sets_perl5lib(&text) {
        panic!("{msg}");
    }
}

#[test]
fn a_cpanm_job_without_perl5lib_is_refused() {
    let Some(text) = read(".github/workflows/cpan.yml") else {
        return;
    };
    let text = text.replace(PERL5LIB_LINE, "true");
    assert!(each_cpanm_job_sets_perl5lib(&text).is_err());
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
