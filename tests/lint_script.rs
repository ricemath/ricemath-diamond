//! Isolated checks of language selection, findings, and missing lint tools.

#![cfg(unix)]

#[cfg(test)]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("/usr/bin/git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn tree(name: &str) -> Option<Tree> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !source.is_dir() {
        println!("SKIP: tools/ is not in this package");
        return None;
    }
    assert!(source.join("lint.sh").is_file(), "tools/lint.sh is missing");
    let root = std::env::temp_dir().join(format!("diamond_lint_{name}_{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let tree = Tree(root);
    for folder in ["tools", "wasm", "excel", "bin", "home"] {
        fs::create_dir(tree.0.join(folder)).unwrap();
    }
    fs::copy(source.join("lint.sh"), tree.0.join("tools/lint.sh")).unwrap();
    fs::write(tree.0.join("wasm/check.mjs"), "// syntax check\n").unwrap();
    fs::write(tree.0.join("excel/.keep"), "").unwrap();
    for tool in [
        "dirname", "mktemp", "sort", "cut", "grep", "cat", "touch", "rm", "git",
    ] {
        std::os::unix::fs::symlink(format!("/usr/bin/{tool}"), tree.0.join("bin").join(tool))
            .unwrap();
    }
    fake(&tree.0, "node", "exit 0");
    fake(&tree.0, "tsc", "exit 0");
    git(&tree.0, &["init", "-q"]);
    git(&tree.0, &["add", "."]);
    git(&tree.0, &["commit", "-qm", "Initial files"]);
    git(&tree.0, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(tree)
}

fn fake(root: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = root.join("bin").join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(root: &Path, args: &[&str]) -> (Output, String) {
    let output = Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(root)
        .env("PATH", root.join("bin"))
        .env("HOME", root.join("home"))
        .env_remove("RICEMATH_JS_TOOLS")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&[output.stdout.clone(), output.stderr.clone()].concat())
        .into_owned();
    (output, text)
}

#[test]
fn clean_branch_names_no_language() {
    let Some(tree) = tree("clean") else { return };
    let (output, text) = run(&tree.0, &[]);
    assert!(output.status.success() && !text.contains("lint:"), "{text}");
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(tree) = tree("untracked") else {
        return;
    };
    fs::write(tree.0.join("wasm/new.mjs"), "// new\n").unwrap();
    let (output, text) = run(&tree.0, &[]);
    assert!(output.status.success(), "{text}");
    assert!(
        text.contains("lint: wasm is done") && !text.contains("lint: excel"),
        "{text}"
    );
}

#[test]
fn committed_and_working_changes_select_only_their_language() {
    let Some(tree) = tree("committed") else {
        return;
    };
    fs::write(tree.0.join("wasm/check.mjs"), "// changed\n").unwrap();
    for args in [
        &[][..],
        &["add", "wasm/check.mjs"][..],
        &["commit", "-qm", "Change wasm"][..],
    ] {
        if !args.is_empty() {
            git(&tree.0, args);
        }
        let (output, text) = run(&tree.0, &[]);
        assert!(
            output.status.success()
                && text.contains("lint: wasm is done")
                && !text.contains("lint: excel"),
            "{text}"
        );
    }
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(tree) = tree("finding") else { return };
    fake(&tree.0, "node", "echo syntax-finding; exit 1");
    let (output, text) = run(&tree.0, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("syntax-finding") && text.contains("lint: wasm has findings"),
        "{text}"
    );
}

#[test]
fn missing_tool_fails() {
    let Some(tree) = tree("missing") else { return };
    fs::remove_file(tree.0.join("bin/node")).unwrap();
    let (output, text) = run(&tree.0, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("node") && text.contains("lint: wasm has findings"),
        "{text}"
    );
}

#[test]
fn untracked_source_is_actually_linted() {
    let Some(tree) = tree("new_finding") else {
        return;
    };
    fs::write(tree.0.join("wasm/new.mjs"), "broken\n").unwrap();
    fake(
        &tree.0,
        "node",
        "case \"$*\" in *new.mjs*) echo new-finding; exit 1;; esac",
    );
    let (output, text) = run(&tree.0, &[]);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("new-finding") && text.contains("lint: wasm has findings"),
        "{text}"
    );
}

#[test]
fn list_names_present_languages_without_running_tools() {
    let Some(tree) = tree("list") else { return };
    fs::remove_file(tree.0.join("bin/node")).unwrap();
    let (output, text) = run(&tree.0, &["--list"]);
    assert!(output.status.success(), "{text}");
    assert_eq!(text, "wasm\nexcel\n");
}

#[test]
fn all_checks_other_languages_after_a_finding() {
    let Some(tree) = tree("all") else { return };
    fake(&tree.0, "node", "echo syntax-finding; exit 1");
    let (output, text) = run(&tree.0, &["--all"]);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("lint: wasm has findings") && text.contains("lint: excel is done"),
        "{text}"
    );
}
