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
