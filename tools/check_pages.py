"""Check the user pages: docs/pages/functions.md and every page with the user-page line.

Usage: tools/check_pages.py [--self-test]
Standard library only. Exit 0 when all checks pass, 1 otherwise.
"""
import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-diamond/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    f"[Rust]({BASE}README.md) | [Go]({BASE}go/README.md) | [Python]({BASE}python/README.md) | "
    f"[JavaScript and TypeScript]({BASE}wasm/js/README.md) | [C]({BASE}docs/c-api.md) | "
    f"[R (under construction)]({UC}r) | [Perl]({BASE}docs/perl.md) | "
    f"[Java (under construction)]({UC}java) | [Ada (under construction)]({UC}ada) | "
    f"[Kotlin (under construction)]({UC}kotlin) | [Fortran (under construction)]({UC}fortran) | "
    f"[MATLAB and Octave]({BASE}docs/matlab.md) | [C# and .NET (under construction)]({UC}csharp) | "
    f"[Excel]({BASE}docs/excel.md) | [PHP (under construction)]({UC}php) | "
    f"[Swift (under construction)]({UC}swift) | [Visual Basic (under construction)]({UC}vb)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NO_RELEASE_NOTES = {"docs/pages/functions.md", "docs/pages/under-construction.md"}
PLAIN = "**In plain words:**"


def norm(name: str) -> str:
    """Return the name in lower case without underscores."""
    return name.replace("_", "").lower()


def root_functions(root: Path) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    text = (root / "src/lib.rs").read_text()
    names = []
    for m in re.finditer(r"pub use \w+::(\{[^}]*\}|\w+);", text):
        found = re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))
        names.extend(n for n in found if re.fullmatch(r"[a-z][a-z0-9_]*", n))
    return names


def plain_paragraphs(text: str) -> dict[str, str | None]:
    """Map normalized function name to the exact 'In plain words' paragraph."""
    out, current = {}, None
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"###\s+`?([A-Za-z0-9_]+)`?\s*$", line)
        if m:
            current = norm(m.group(1))
            out.setdefault(current, None)
        elif current and line.startswith(PLAIN) and out[current] is None:
            para = [line]
            for nxt in lines[i + 1:]:
                if not nxt.strip():
                    break
                para.append(nxt)
            out[current] = "\n".join(para)
    return out


def check_functions_md(root: Path, funcs: list[str], errs: list[str]) -> dict[str, str]:
    """Check the function sections of functions.md and return the paragraphs."""
    path = root / "docs/pages/functions.md"
    if not path.exists():
        errs.append("docs/pages/functions.md: missing")
        return {}
    paras = plain_paragraphs(path.read_text())
    for f in funcs:
        if norm(f) not in paras:
            errs.append(f"docs/pages/functions.md: no ### header for {f}")
        elif not paras[norm(f)]:
            errs.append(f"docs/pages/functions.md: no 'In plain words' paragraph for {f}")
    return {k: v for k, v in paras.items() if v}


def split_technical(text: str) -> str:
    """Drop the last section Technical notes."""
    idx = text.find("\n## Technical notes")
    return text if idx < 0 else text[:idx]


def check_text(rel: str, text: str, errs: list[str]) -> None:
    """Check the Languages line, footer, release notes and banned text of one page."""
    if LANGUAGES not in text:
        errs.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or changed")
    if rel not in NO_RELEASE_NOTES and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: '## Release notes' is missing")
    low = split_technical(text).replace(LANGUAGES, "").lower()
    errs.extend(f"{rel}: banned text '{b}'" for b in BANNED if b.lower() in low)


def check_page(
    rel: str, text: str, funcs: list[str], paras: dict[str, str], errs: list[str]
) -> bool:
    """Check one page. Return False when it has no user-page line."""
    if MARKER not in text:
        return False
    check_text(rel, text, errs)
    body = split_technical(text).replace(LANGUAGES, "")
    scan = re.sub(r"^Not in this language:.*$", "", body, flags=re.MULTILINE)
    words = {norm(w) for w in re.findall(r"[A-Za-z0-9_]+", scan)}
    words |= {norm(w)[3:] for w in re.findall(r"New[A-Za-z0-9_]+", scan)}
    documented = [f for f in funcs if norm(f) in words]
    if not documented:
        return True
    left_out = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        left_out |= {norm(w) for w in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    for f in funcs:
        if norm(f) not in words and norm(f) not in left_out:
            errs.append(f"{rel}: function {f} has no section and no 'Not in this language' line")
    for f in documented:
        para = paras.get(norm(f))
        if para and para not in text:
            errs.append(f"{rel}: the 'In plain words' paragraph of {f} differs from functions.md")
    return True


def check(root: Path | str) -> list[str]:
    """Run all checks under root and return the faults."""
    root = Path(root)
    errs = []
    funcs = root_functions(root)
    paras = check_functions_md(root, funcs, errs)
    rels = PAGES + sorted(str(p.relative_to(root)) for p in
                          list((root / "docs").glob("*.md")) + list((root / "docs/pages").glob("*.md")))
    for rel in dict.fromkeys(rels):
        if (root / rel).exists():
            check_page(rel, (root / rel).read_text(), funcs, paras, errs)
    return errs


def write(root: Path | str, rel: str, text: str) -> None:
    """Write a test file."""
    p = Path(root) / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text)


def self_test() -> int:
    """Run each fault case on a small tree."""
    fx = "### alpha_fn\n\n" + PLAIN + " Tells a thing.\n\n### beta_fn\n\n" + PLAIN + " Tells more.\n\n"
    good_fm = "# t\n\n## Group\n\n" + fx + LANGUAGES + "\n\n" + FOOTER + "\n\n" + MARKER + "\n"
    page = ("# P\n\n" + LANGUAGES + "\n\n### AlphaFn\n\n" + PLAIN + " Tells a thing.\n\n"
            "### NewBetaFn\n\n" + PLAIN + " Tells more.\n\n## Release notes\n\nNew.\n\n" + FOOTER + "\n\n" + MARKER + "\n")
    cases = [
        ("good", good_fm, page, None),
        ("missing section", good_fm, page.replace("### NewBetaFn", "### Other").replace("Tells more.", "x"), "no section"),
        ("not-in-language", good_fm, page.replace("### NewBetaFn", "### Other").replace("Tells more.", "x")
         + "\nNot in this language: beta_fn\n", None),
        ("changed words", good_fm, page.replace("Tells a thing.", "Tells a thing!"), "differs"),
        ("no footer", good_fm, page.replace("justanyone.com", "example.com"), "footer"),
        ("banned text", good_fm, page + "\nSee the fixture files.\n", "banned"),
        ("banned in technical notes", good_fm, page.replace(FOOTER, "## Technical notes\n\nThe fixture rule.\n\n" + FOOTER), None),
        ("no languages", good_fm, page.replace("**Languages:**", "**Tongues:**"), "Languages"),
        ("no release notes", good_fm, page.replace("## Release notes", "## News"), "Release notes"),
        ("functions.md header missing", good_fm.replace("### beta_fn", "### gamma"), page, "no ### header"),
        ("functions.md no paragraph", good_fm.replace(PLAIN + " Tells more.", "Tells more."), page, "paragraph"),
    ]
    bad = 0
    for name, fm, pg, want in cases:
        with tempfile.TemporaryDirectory() as d:
            write(d, "src/lib.rs", "pub use a::{alpha_fn, beta_fn};\npub use a::Thing;\n")
            write(d, "docs/pages/functions.md", fm)
            write(d, "go/README.md", pg)
            errs = check(d)
            ok = (not errs) if want is None else any(want in e and "go/README.md" in e or want in e for e in errs)
            if want is not None and name.startswith("functions.md"):
                ok = any("docs/pages/functions.md" in e and want in e for e in errs)
            print(("ok   " if ok else "FAIL ") + name + ("" if ok else f": {errs}"))
            bad += not ok
    return 1 if bad else 0


def main() -> int:
    """Run the self test or the check."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path(__file__).resolve().parent.parent)
    for e in errs:
        print("check_pages: " + e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
