//! Repository check: README and guide links resolve to files of the repository. Some targets are not
//! in the crates.io package, so this test is left out of it (`Cargo.toml` `include`) and runs in
//! `tools/gate.sh`.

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
