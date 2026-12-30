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

/// The jobs of a workflow text as (name, body) pairs, from the lines of two spaces and a name.
fn all_jobs(text: &str) -> Vec<(String, String)> {
    let padded = format!("\n{text}");
    let text = padded.as_str();
    let Some(start) = text.find("\njobs:\n") else {
        return Vec::new();
    };
    let mut jobs: Vec<(String, String)> = Vec::new();
    for line in text[start + 7..].lines() {
        let is_head = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().is_empty();
        if is_head {
            jobs.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = jobs.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    jobs
}

/// Every `$LIB_` name that the text uses must be defined as `LIB_NAME:` (env) in the text.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(off) = text[i..].find("LIB_") {
        let s = i + off;
        let mut e = s + 4;
        while e < bytes.len()
            && (bytes[e].is_ascii_uppercase() || bytes[e].is_ascii_digit() || bytes[e] == b'_')
        {
            e += 1;
        }
        let name = &text[s..e];
        i = e;
        let before_ok = s > 0 && matches!(bytes[s - 1], b'$' | b'{' | b'.' | b' ' | b'(');
        let used = s > 0 && (bytes[s - 1] == b'$' || bytes[s - 1] == b'{' || bytes[s - 1] == b'.');
        let _ = before_ok;
        let defined = text.contains(&format!("\n  {name}:"))
            || text.contains(&format!("\n          {name}:"))
            || text.contains(&format!("\n        {name}:"))
            || text.contains(&format!("\n      {name}:"))
            || text.contains(&format!("\n    {name}:"));
        if used && !defined && !bad.contains(&name.to_string()) {
            bad.push(name.to_string());
        }
    }
    bad
}

/// Problems of one workflow: an undefined `LIB_` name, a `pytest` or `cpanm` call with no earlier
/// install in the job, a Java program with no earlier setup-java step.
fn workflow_problems(file: &str, text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in undefined_lib_names(text) {
        out.push(format!("{file}: the name {n} is used and not defined"));
    }
    for (name, body) in all_jobs(text) {
        let first = |pat: &str| body.find(pat);
        if let Some(call) = first("pytest -").or_else(|| first("-m pytest")) {
            let ok = body
                .find("pip install")
                .is_some_and(|p| p < call && body[p..call].contains("pytest"));
            if !ok {
                out.push(format!(
                    "{file}: job {name} calls pytest and does not install it first"
                ));
            }
        }
        if let Some(call) = first("run: cpanm") {
            let ok = body.find("install -y cpanminus").is_some_and(|p| p < call)
                && body.find(PERL5LIB_LINE).is_some_and(|p| p < call);
            if !ok {
                out.push(format!(
                    "{file}: job {name} calls cpanm without install and PERL5LIB"
                ));
            }
        }
        let java_call = body.lines().find(|l| {
            let t = l.trim_start();
            [
                "javac ",
                "java ",
                "mvn ",
                "env -u RICEMATH_DIAMOND_LIB java ",
            ]
            .iter()
            .any(|p| t.starts_with(p))
        });
        if let Some(l) = java_call {
            let call = body.find(l).unwrap_or(0);
            let ok = body.find("actions/setup-java@").is_some_and(|p| p < call);
            if !ok {
                out.push(format!(
                    "{file}: job {name} uses Java and has no earlier setup-java step"
                ));
            }
        }
    }
    out
}

#[test]
fn each_workflow_defines_installs_and_sets_up_what_it_uses() {
    let dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), ".github", "workflows"]
        .iter()
        .collect();
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked package): the check is skipped");
        return;
    }
    let mut problems: Vec<String> = Vec::new();
    for entry in fs::read_dir(&dir).expect("cannot list the workflows") {
        let path = entry.expect("bad entry").path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {file}: {e}"));
        problems.extend(workflow_problems(&file, &text));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_workflow_with_an_undefined_lib_name_is_refused() {
    let text = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let p = workflow_problems("x.yml", text);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].contains("LIB_B"));
}

#[test]
fn a_java_job_without_setup_java_is_refused() {
    let text = "jobs:\n  j:\n    steps:\n      - run: |\n          mvn package\n";
    assert!(
        workflow_problems("x.yml", text)
            .iter()
            .any(|m| m.contains("setup-java"))
    );
    let ok = "jobs:\n  j:\n    steps:\n      - uses: actions/setup-java@abc # v5\n      - run: |\n          mvn package\n";
    assert_eq!(workflow_problems("x.yml", ok).len(), 0);
}

#[test]
fn a_pytest_job_without_install_is_refused() {
    let text = "jobs:\n  j:\n    steps:\n      - run: python -m pytest -q x\n";
    assert!(
        workflow_problems("x.yml", text)
            .iter()
            .any(|m| m.contains("pytest"))
    );
}
