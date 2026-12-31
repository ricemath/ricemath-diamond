"""Check docs/pages/functions.md and every page with the user-page line.

Use: tools/check_pages.py [--self-test]. Standard library only.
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
    f"[R]({BASE}r/README.md) | [Perl]({BASE}docs/perl.md) | "
    f"[Java]({BASE}java/README.md) | [Ada (under construction)]({UC}ada) | "
    f"[Kotlin]({BASE}kotlin/README.md) | [Fortran]({BASE}fortran/README.md) | "
    f"[COBOL]({BASE}cobol/README.md) | "
    f"[MATLAB and Octave]({BASE}docs/matlab.md) | [C# and .NET]({BASE}csharp/README.md) | "
    f"[Excel]({BASE}docs/excel.md) | [PHP]({BASE}php/README.md) | "
    f"[Swift]({BASE}swift/README.md) | [Visual Basic]({BASE}vb/README.md)"
)
IN_PREPARATION = "<!-- package: in preparation -->"
NEW_LANGUAGE_PAGES = ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
    r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md",
         "java/README.md", "csharp/README.md", "r/README.md", "cobol/README.md",
         *NEW_LANGUAGE_PAGES]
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
    out, current, lines = {}, None, text.split("\n")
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


def check_text(rel: str, text: str, errs: list[str]) -> None:
    """Check the Languages line, footer, release notes and banned text of one page."""
    if LANGUAGES not in text:
        errs.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or changed")
    if rel not in NO_RELEASE_NOTES and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: '## Release notes' is missing")
    low = text.split("\n## Technical notes", 1)[0].replace(LANGUAGES, "")
    for line, content in enumerate(low.splitlines(), 1):
        if content.lstrip().startswith("|"):
            continue
        if REGISTRY_ABSENCE.search(content):
            errs.append(f"{rel}:{line}: registry availability claim must use install instructions")
    errs.extend(f"{rel}: banned text '{b}'" for b in BANNED if b.lower() in low)


def check_page(
    rel: str, text: str, funcs: list[str], paras: dict[str, str], errs: list[str]
) -> bool:
    """Check one page. Return False when it has no user-page line."""
    if MARKER not in text:
        return False
    check_text(rel, text, errs)
    if IN_PREPARATION in text:
        return True
    body =text.split("\n## Technical notes", 1)[0].replace(LANGUAGES, "")
    scan = re.sub(r"^Not in this language:.*$", "", body, flags=re.MULTILINE)
    words = {norm(w) for w in re.findall(r"[A-Za-z0-9_]+", scan)}
    words |= {norm(w)[3:] for w in re.findall(r"New[A-Za-z0-9_]+", scan)}
    documented = [f for f in funcs if norm(f) in words]
    if not documented:
        if rel in NEW_LANGUAGE_PAGES:
            errs.append(f"{rel}: no function text and no '{IN_PREPARATION}' line")
        return True
    left_out: set[str] = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        left_out |= {norm(w) for w in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    errs.extend(
        f"{rel}: function {f} has no section and no 'Not in this language' line"
        for f in funcs
        if norm(f) not in words and norm(f) not in left_out
    )
    for f in documented:
        para = paras.get(norm(f))
        if para and para not in text:
            errs.append(f"{rel}: the 'In plain words' paragraph of {f} differs from functions.md")
    return True


def check(root: Path | str) -> list[str]:
    """Run all checks under root and return the faults."""
    root = Path(root)
    errs: list[str] = []
    funcs = root_functions(root)
    paras = check_functions_md(root, funcs, errs)
    found = [*(root / "docs").glob("*.md"), *(root / "docs/pages").glob("*.md")]
    rels = PAGES + sorted(str(p.relative_to(root)) for p in found)
    for rel in dict.fromkeys(rels):
        if (root / rel).exists():
            check_page(rel, (root / rel).read_text(), funcs, paras, errs)
    return errs


def self_test() -> int:
    """Run each fault case on a small tree."""
    one, two = PLAIN + " Tells a thing.", PLAIN + " Tells more."
    tail = FOOTER + "\n\n" + MARKER + "\n"
    fm = f"# t\n\n### alpha_fn\n\n{one}\n\n### beta_fn\n\n{two}\n\n{LANGUAGES}\n\n{tail}"
    page = f"# P\n\n{LANGUAGES}\n\n### AlphaFn\n\n{one}\n\n### NewBetaFn\n\n{two}\n\n"
    page += f"## Release notes\n\nNew.\n\n{tail}"
    no_beta = page.replace("### NewBetaFn", "### Other").replace("Tells more.", "x")
    technical = page.replace(FOOTER, "## Technical notes\n\nThe fixture rule.\n\n" + FOOTER)
    cases = [
        ("good", fm, page, None),
        ("missing section", fm, no_beta, "no section"),
        ("not-in-language", fm, no_beta + "\nNot in this language: beta_fn\n", None),
        ("changed words", fm, page.replace("a thing.", "a thing!"), "differs"),
        ("no footer", fm, page.replace("justanyone.com", "example.com"), "footer"),
        ("banned text", fm, page + "\nSee the fixture files.\n", "banned"),
        (
            "registry absence",
            fm,
            page.replace("NewBetaFn", "The package is not on NuGet yet.\n\nNewBetaFn"),
            "go/README.md:",
        ),
        ("banned in technical notes", fm, technical, None),
        ("no languages", fm, page.replace("**Languages:**", "**Tongues:**"), "Languages"),
        ("no release notes", fm, page.replace("## Release notes", "## News"), "Release notes"),
        ("header missing", fm.replace("### beta_fn", "### gamma"), page, "no ### header"),
        ("no paragraph", fm.replace(two, "Tells more."), page, "paragraph"),
    ]
    prep = f"# K\n\n{LANGUAGES}\n\nThe Kotlin package is in preparation.\n\n"
    prep = IN_PREPARATION + "\n" + prep + f"## Release notes\n\nNo release yet.\n\n{tail}"
    kt = "kotlin/README.md"
    cases += [
        ("in preparation", fm, prep, None, kt),
        ("in preparation, no footer", fm, prep.replace("justanyone.com", "x.com"), "footer", kt),
        ("language page with no line and no functions", fm, prep.replace(IN_PREPARATION, ""),
         "no function text", kt),
    ]
    bad = 0
    for name, functions_md, pg, want, *rest in cases:
        with tempfile.TemporaryDirectory() as d:
            files = {"src/lib.rs": "pub use a::{alpha_fn, beta_fn};\npub use a::Thing;\n",
                     "docs/pages/functions.md": functions_md, (rest or ["go/README.md"])[0]: pg}
            for rel, text in files.items():
                (Path(d) / rel).parent.mkdir(parents=True, exist_ok=True)
                (Path(d) / rel).write_text(text)
            errs = check(d)
            ok = not errs if want is None else any(want in e for e in errs)
            print(("ok   " if ok else "FAIL ") + name + ("" if ok else f": {errs}"))
            bad += not ok
    return int(bad > 0)


def main() -> int:
    """Run the self test or the check."""
    if "--self-test" in sys.argv:
        return self_test()
    errs = check(Path(__file__).resolve().parent.parent)
    print("\n".join("check_pages: " + e for e in errs) or "check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
