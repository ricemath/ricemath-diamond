//! Offline contract checks for C archive builds and tag-only release publication.
#![cfg(test)]

use std::fs;
use std::path::Path;

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";

fn read_repo_file(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

fn assert_contract(text: &str, required: &[&str]) {
    for item in required.iter().chain(TARGETS.iter()) {
        assert!(text.contains(item), "missing contract item: {item}");
    }
}

fn pins_are_full_hashes(text: &str) -> bool {
    let mut count = 0;
    for line in text.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            count += 1;
            let Some((_, revision)) = action.trim().split_once('@') else {
                return false;
            };
            let hash = revision.split_whitespace().next().unwrap_or_default();
            if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 3
}

fn release_is_tag_push_only(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .eq([RELEASE_IF])
        && release.contains("    needs: build\n")
        && !build.contains("gh release")
}

#[test]
fn workflow_builds_five_targets_and_releases_only_tag_pushes() -> std::io::Result<()> {
    let text = read_repo_file(".github/workflows/c-release.yml")?;
    assert_contract(
        &text,
        &[
            "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
            "permissions:\n  contents: read",
            "fail-fast: false",
            "cargo build --offline --locked --release --target",
            "capi/include/\"$LIB_HEADER\"",
            "LIB_HEADER: ricemath_diamond.h",
            "LIB_CAPI_FILE: ricemath_diamond_capi",
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE",
            "ubuntu-24.04-arm",
            "macos-15-intel",
            "macos-15",
            "windows-2025",
            "gzip.GzipFile",
            "mtime=0",
            "zipfile.ZipFile",
            "sha256sum -c SHA256SUMS.txt",
            "gh release view",
            "gh release create",
            "gh release upload",
            "--clobber",
            "contents: write",
            "secrets.GITHUB_TOKEN",
        ],
    );
    assert!(pins_are_full_hashes(&text));
    assert!(release_is_tag_push_only(&text));
    Ok(())
}

#[test]
fn workflow_has_ten_matrix_entries_with_levels_and_no_fma() -> std::io::Result<()> {
    let text = read_repo_file(".github/workflows/c-release.yml")?;
    let build = text.split_once("\n  release:\n").map_or("", |(b, _)| b);
    assert_eq!(build.matches("          - target: ").count(), 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(build.matches(&format!("level: {level}")).count(), 2);
    }
    assert!(build.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert!(build.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("python/tests/test_replay.py"));
    assert!(build.contains("built and not run"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    Ok(())
}

#[test]
fn c_docs_list_the_archive_table_with_the_normal_archive_first() -> std::io::Result<()> {
    let docs = read_repo_file("docs/c-api.md")?;
    let baseline = docs.find("| baseline | Normal, recommended |");
    let v3 = docs.find("| x86-64-v3 |");
    assert!(baseline.is_some() && v3.is_some() && baseline < v3);
    assert!(docs.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    Ok(())
}

#[test]
fn unsafe_mutations_reject_manual_publication_and_unpinned_actions() -> std::io::Result<()> {
    let text = read_repo_file(".github/workflows/c-release.yml")?;
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: always()",
        &format!("{RELEASE_IF}\n    if: always()"),
        "",
    ] {
        assert!(!release_is_tag_push_only(
            &text.replace(RELEASE_IF, replacement)
        ));
    }
    let unpinned = text.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7.0.1",
    );
    assert!(!pins_are_full_hashes(&unpinned));
    Ok(())
}

#[test]
fn c_docs_include_archive_names_targets_and_verification() -> std::io::Result<()> {
    let docs = read_repo_file("docs/c-api.md")?;
    assert_contract(
        &docs,
        &[
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-diamond/releases",
            "ricemath-diamond-capi-<version>-<target>",
            "sha256sum -c SHA256SUMS.txt",
        ],
    );
    Ok(())
}

/// The `LIB_` names that the workflow reads, as `$LIB_X` or `${LIB_X}`.
fn used_lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (at, _) in text.match_indices('$') {
        let rest = text[at + 1..].strip_prefix('{').unwrap_or(&text[at + 1..]);
        if rest.starts_with("LIB_") {
            names.push(
                rest.chars()
                    .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                    .collect(),
            );
        }
    }
    names
}

/// The names defined in the top-level `env:` block (two-space indented `LIB_...:` lines).
fn defined_lib_names(text: &str) -> Vec<String> {
    let block = text.split_once("\nenv:\n").map_or("", |(_, rest)| {
        rest.split_once("\nconcurrency:")
            .map_or(rest, |(env, _)| env)
    });
    block
        .lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split_once(':').map(|(name, _)| name))
        .filter(|name| name.starts_with("LIB_"))
        .map(str::to_string)
        .collect()
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let defined = defined_lib_names(text);
    let mut missing: Vec<String> = used_lib_names(text)
        .into_iter()
        .filter(|name| !defined.contains(name))
        .collect();
    missing.sort();
    missing.dedup();
    missing
}

#[test]
fn every_lib_name_used_in_the_c_workflow_is_defined_in_its_env_block() -> std::io::Result<()> {
    let text = read_repo_file(".github/workflows/c-release.yml")?;
    assert!(!used_lib_names(&text).is_empty(), "no $LIB_ name is used");
    assert_eq!(undefined_lib_names(&text), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_workflow_copy_with_an_undefined_lib_name_is_refused() -> std::io::Result<()> {
    let text = read_repo_file(".github/workflows/c-release.yml")?;
    let broken = text.replace("  LIB_HEADER: ricemath_diamond.h\n", "");
    assert_eq!(undefined_lib_names(&broken), vec!["LIB_HEADER".to_string()]);
    Ok(())
}
