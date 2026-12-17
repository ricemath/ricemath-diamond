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
    assert!(
        lines
            .next()
            .unwrap_or_default()
            .starts_with("**Languages:**")
    );
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(
        !description.starts_with('#'),
        "description must follow the title"
    );
    assert!(
        description.contains("quantum"),
        "description must say what the crate calculates"
    );
}

#[test]
fn readme_sections_are_in_user_order() {
    // Given the README, when headings are found, then the sections come in the page order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = heading_at(README, heading);
        assert!(at.is_some(), "missing {heading}");
        let at = at.unwrap_or_default();
        assert!(at >= last, "{heading} is out of order");
        last = at;
    }
    assert!(heading_at(README, "## Other languages").is_none());
    let install = heading_at(README, "## Install").unwrap_or_default();
    let quick = heading_at(README, "## Quick start").unwrap_or_default();
    let install_text = README.get(install..quick).unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-diamond"));
    let languages = README.find("**Languages:**").unwrap_or(usize::MAX);
    assert!(
        languages < install,
        "the Languages line comes before Install"
    );
    let footer = README.find("<!-- user-page -->").unwrap_or_default();
    assert!(footer > last, "the footer is the end of the page");
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_has_a_section_with_all_parts_for_each_root_function() {
    // Given the root functions, when the sections are read, then each has all parts in order.
    let functions = README
        .split("\n## Errors")
        .next()
        .and_then(|text| text.split("\n## Functions").nth(1))
        .unwrap_or_default();
    let mut names = Vec::new();
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, list)) = statement.split_once("::{") {
            names.extend(list.trim_end_matches('}').split(',').map(str::trim));
        }
    }
    names.retain(|name| name.starts_with(char::is_lowercase));
    assert_eq!(names.len(), 23);
    for name in names {
        let heading = format!("\n### `{name}`\n");
        let section = functions
            .split(&heading)
            .nth(1)
            .unwrap_or_else(|| panic!("no section for {name}"))
            .split("\n### ")
            .next()
            .unwrap_or_default();
        let mut last = 0;
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            ". Limits: ",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            let at = section.find(part);
            assert!(at.is_some(), "{name} has no {part}");
            let at = at.unwrap_or_default();
            assert!(at >= last, "{name}: {part} is out of order");
            last = at;
        }
        assert!(
            section.contains(&format!("pub fn {name}<T: Float>")),
            "{name} call"
        );
    }
}

#[test]
fn readme_tables_have_at_most_three_columns() {
    // Given README.md, when each table row is measured, then it has fewer than four columns.
    for line in README.lines().filter(|line| line.starts_with('|')) {
        let columns = line.matches(" | ").count() + 1;
        assert!(columns < 4, "wide table row: {line}");
    }
}

#[test]
fn readme_rust_lines_fit_the_narrow_column() {
    // Given each Rust block, when its lines are measured, then none passes 72 characters.
    for block in README.split("```rust\n").skip(1) {
        let code = block.split("```").next().unwrap_or_default();
        for line in code.lines() {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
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
fn readme_has_release_notes_with_dates_and_no_progress_table() {
    // Given the README, when it is searched, then it has dated release notes, the footer and no progress text.
    assert!(README.contains("### ricemath-diamond 0.1.2 (2026-12-14)"));
    assert!(README.contains("### ricemath-diamond 0.1.1 (2026-12-08)"));
    assert!(README.contains("### ricemath-diamond 0.1.0 (2026-12-07)"));
    assert!(README.contains("**[justanyone.com](https://justanyone.com)**"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]"));
    assert!(!README.contains("not yet published"));
    assert!(!README.contains("Status:"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when links are read, then each is an absolute github link or a # link.
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with('#')
                || target.starts_with("https://github.com/ricemath/ricemath-diamond/")
                || target.starts_with("https://justanyone.com"),
            "link {target}"
        );
    }
}
