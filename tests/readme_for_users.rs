//! Checks that README.md is a crate page for Rust users, with no text about repository work.

const README: &str = include_str!("../README.md");

/// Byte position of a heading line, so that a heading text inside a sentence does not count.
fn heading_at(text: &str, heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when the first lines are read, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-diamond"));
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(
        !description.starts_with('#'),
        "description must follow the title"
    );
    assert!(
        description.contains("diamond-norm"),
        "description must say what the crate calculates"
    );
}

#[test]
fn readme_sections_are_in_user_order() {
    // Given the README, when headings are found, then Install, Example and Citations come in this order.
    let install = heading_at(README, "## Install");
    let example = heading_at(README, "## Example");
    let citations = heading_at(README, "## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example, "Install comes before Example");
    assert!(
        example < citations,
        "Example comes before Citations and licence"
    );
    assert!(README.contains("cargo add ricemath-diamond"));
    let install_text = README
        .get(install.unwrap_or_default()..example.unwrap_or_default())
        .unwrap_or_default();
    assert!(
        install_text.contains("cargo add ricemath-diamond"),
        "install command is under Install"
    );
    if let Some(other) = heading_at(README, "## Other languages") {
        assert!(example < Some(other), "Other languages comes after Example");
        assert!(
            Some(other) < citations,
            "Other languages comes before Citations and licence"
        );
    }
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given the README, when Other languages is read, then each language header has a status and a link.
    let Some(start) = heading_at(README, "## Other languages") else {
        return;
    };
    let section = README
        .get(start..)
        .unwrap_or_default()
        .split("\n## ")
        .next()
        .unwrap_or_default();
    let headers = [
        "### Python",
        "### C",
        "### WebAssembly and JavaScript",
        "### Go",
        "### Perl",
        "### Excel (Office add-in)",
        "### MATLAB and Octave",
    ];
    let mut last = 0;
    for header in headers {
        let at = heading_at(section, header);
        assert!(at.is_some(), "missing {header}");
        let at = at.unwrap_or_default();
        assert!(at >= last, "{header} is out of order");
        last = at;
        let body = section
            .get(at + header.len()..)
            .unwrap_or_default()
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} needs a status"
        );
        assert!(body.contains("]("), "{header} needs a link");
    }
}
