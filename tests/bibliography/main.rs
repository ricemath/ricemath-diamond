//! Tests of `tools/bibliography.py --check`: each failure on a small sample tree, and one pass.
//! The sample tree has one source file `src/a.rs` with `pub fn alpha` and `pub fn beta`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SRC: &str = "pub fn alpha() {}\npub fn beta() {}\n";
const WORKS: &str =
    "[w1]\nkind = \"book\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const METHODS: &str = "# M\n\n## alpha\n\ntext\n\n## beta\n\ntext\n";

/// Builds a sample tree, then runs the check. Returns (success, output).
fn run(tag: &str, functions: &str, gaps: &str, first: &str, works: &str) -> (bool, String) {
    let root: PathBuf = std::env::temp_dir().join(format!("bib-test-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["src", "docs/bibliography", "docs/methods", "docs/pages"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let files = [
        ("src/a.rs", SRC),
        ("docs/methods/a.md", METHODS),
        ("docs/bibliography/works.toml", works),
        ("docs/bibliography/functions.toml", functions),
        ("docs/missing-citations.txt", gaps),
        ("docs/bibliography/first-gaps.txt", first),
    ];
    for (name, text) in files {
        fs::write(root.join(name), text).unwrap();
    }
    let tool = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let args = [
        "-I",
        tool.to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--src",
        "src/a.rs",
    ];
    // Write first, so that only the register can fail; then check.
    let w = Command::new("python3")
        .args(args)
        .arg("--write")
        .output()
        .unwrap();
    assert!(
        w.status.success(),
        "write failed: {}",
        String::from_utf8_lossy(&w.stderr)
    );
    let out = Command::new("python3")
        .args(args)
        .arg("--check")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let _ = fs::remove_dir_all(&root);
    (out.status.success(), text)
}

fn entry(name: &str, extra: &str) -> String {
    format!("[\"{name}\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#{name}\"\n{extra}\n")
}

const GOOD_REF: &str =
    "refs = [{ work = \"w1\", locator = \"ch. 1\", read = \"direct\", role = \"formula\" }]\n";
const NONE_REF: &str =
    "refs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n";

#[test]
fn passes_on_a_complete_register() {
    let f = entry("alpha", GOOD_REF) + &entry("beta", GOOD_REF);
    let (ok, text) = run("pass", &f, "", "", WORKS);
    assert!(ok, "{text}");
}

#[test]
fn function_without_entry_fails_and_is_named() {
    let (ok, text) = run("noentry", &entry("alpha", GOOD_REF), "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("beta: no entry"), "{text}");
}

#[test]
fn incomplete_function_must_be_in_gap_list() {
    let f = entry("alpha", GOOD_REF) + &entry("beta", NONE_REF);
    let (ok, text) = run("notgap", &f, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("beta: not complete"), "{text}");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let f = entry("alpha", GOOD_REF) + &entry("beta", NONE_REF);
    let (ok, text) = run("newgap", &f, "beta\treason\n", "", WORKS);
    assert!(!ok);
    assert!(
        text.contains("not in docs/bibliography/first-gaps.txt"),
        "{text}"
    );
    let (ok, text) = run("oldgap", &f, "beta\treason\n", "beta\n", WORKS);
    assert!(ok, "{text}");
}

#[test]
fn complete_function_in_gap_list_fails() {
    let f = entry("alpha", GOOD_REF) + &entry("beta", GOOD_REF);
    let (ok, text) = run("donegap", &f, "beta\treason\n", "beta\n", WORKS);
    assert!(!ok);
    assert!(text.contains("beta: complete, so remove it"), "{text}");
}

#[test]
fn entry_for_missing_function_fails() {
    let f = entry("alpha", GOOD_REF) + &entry("beta", GOOD_REF) + &entry("gamma", GOOD_REF);
    let (ok, text) = run("ghost", &f, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("gamma: no such public function"), "{text}");
}

#[test]
fn ref_to_unknown_work_fails() {
    let bad = GOOD_REF.replace("w1", "w9");
    let f = entry("alpha", GOOD_REF) + &entry("beta", &bad);
    let (ok, text) = run("nowork", &f, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("work 'w9'"), "{text}");
}

#[test]
fn via_without_a_work_and_missing_heading_fail() {
    let via =
        "refs = [{ work = \"w1\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]\n";
    let f = entry("alpha", GOOD_REF) + &entry("beta", via);
    let (ok, text) = run("via", &f, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("`via` must name the work"), "{text}");
    let nohead =
        entry("alpha", GOOD_REF) + &entry("beta", GOOD_REF).replace("a.md#beta", "a.md#nothing");
    let (ok, text) = run("head", &nohead, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("method heading missing"), "{text}");
}

#[test]
fn direct_ref_without_locator_fails() {
    let bad = GOOD_REF.replace("ch. 1", "missing");
    let f = entry("alpha", GOOD_REF) + &entry("beta", &bad);
    let (ok, text) = run("noloc", &f, "", "", WORKS);
    assert!(!ok);
    assert!(text.contains("needs a locator"), "{text}");
}

#[test]
fn made_file_is_written_by_check() {
    // The harness writes first; this test edits works.bib after the write by calling the tool directly.
    let root: PathBuf =
        std::env::temp_dir().join(format!("bib-test-{}-differs", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["src", "docs/bibliography", "docs/methods", "docs/pages"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let f = entry("alpha", GOOD_REF) + &entry("beta", GOOD_REF);
    for (name, text) in [
        ("src/a.rs", SRC),
        ("docs/methods/a.md", METHODS),
        ("docs/bibliography/works.toml", WORKS),
        ("docs/bibliography/functions.toml", f.as_str()),
    ] {
        fs::write(root.join(name), text).unwrap();
    }
    let tool = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let args = [
        "-I",
        tool.to_str().unwrap(),
        "--root",
        root.to_str().unwrap(),
        "--src",
        "src/a.rs",
    ];
    assert!(
        Command::new("python3")
            .args(args)
            .arg("--write")
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("docs/bibliography/works.bib"), "hand edit\n").unwrap();
    let out = Command::new("python3")
        .args(args)
        .arg("--check")
        .output()
        .unwrap();
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(out.status.success(), "a made file is written, not compared");
    assert!(bib.contains("@book{w1,"), "{bib}");
}

#[test]
fn default_sources_cover_the_uncertainty_forms() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .current_dir(&root)
        .args(["-I", "tools/bibliography.py", "--check"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn requested_uncertainty_forms_have_implementations_or_specific_reasons() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for (module, names) in [
        ("pauli", &["depolarizing_diamond", "dephasing_diamond"][..]),
        ("discrim", &["depolarizing_discrimination"][..]),
    ] {
        let list =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let source = fs::read_to_string(root.join("src/uncertain.rs")).unwrap();
        for name in names {
            let row = list
                .lines()
                .find(|line| line.starts_with(&format!("{name}\t")))
                .unwrap();
            assert_eq!(row.split('\t').nth(3), Some("yes"), "{name}");
            assert!(source.contains(&format!("pub fn {name}_u(")), "{name}");
        }
    }
    for (module, names) in [
        (
            "discrim",
            &[
                "unitary_discrimination_from_phases",
                "unitary_discrimination_qubit",
                "unitary_discrimination_copies_from_phases",
                "pauli_channel_discrimination",
                "qubit_ptm_discrimination",
            ][..],
        ),
        ("norms", &["helstrom_success", "schatten_norm"][..]),
    ] {
        let list =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for name in names {
            let row = list
                .lines()
                .find(|line| line.starts_with(&format!("{name}\t")))
                .unwrap();
            let reason = row.split('\t').nth(8).unwrap();
            assert!(reason.starts_with("uncertain: "), "{name}: {reason}");
            assert!(!reason.contains("to do"), "{name}: {reason}");
            assert!(
                reason.contains("list input") || reason.contains("correlations"),
                "{name}: {reason}"
            );
        }
    }
}
