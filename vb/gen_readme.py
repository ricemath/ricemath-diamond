"""Write vb/README.md: fixed text plus the function sections of docs/pages/functions.md.

Use: python3 -I vb/gen_readme.py (from the repository root). Standard library only.
"""
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")


def pascal(name: str) -> str:
    """Return PascalCase of a snake_case name."""
    return "".join(p.capitalize() for p in name.split("_"))


def blocks() -> list[tuple[str, str]]:
    """Return (PascalCase name, rest of the section) for each function of functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text()
    out = []
    for raw in re.split(r"(?m)^(?=### )", text)[1:]:
        block = re.split(r"(?m)^## ", raw)[0].rstrip()
        m = re.match(r"### `?([A-Za-z0-9_]+)`?\n", block)
        if m is None:
            message = "a function section has no heading"
            raise SystemExit(message)
        rest = block[m.end():].replace(
            "../methods/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/methods/",
        ).replace(
            "../images/",
            "https://github.com/ricemath/ricemath-diamond/blob/main/docs/images/",
        )
        out.append((pascal(m.group(1)), rest))
    return out


def main() -> None:
    """Write the page."""
    items = blocks()
    table = "| Function | Visual Basic call |\n| --- | --- |\n" + "".join(
        f"| [{n}](#{n.lower()}) | `Diamond.{n}(...)` |\n" for n, _ in items)
    secs = "\n".join(
        f"### {n}\n\n**Visual Basic call:** `Diamond.{n}(...)`, with `Double` or with `Single` "
        f"arguments.\n{rest}\n" for n, rest in items)
    head = (ROOT / "vb/page-head.md").read_text().replace("@LANGUAGES@", check_pages.LANGUAGES)
    tail = (ROOT / "vb/page-tail.md").read_text().replace("@FOOTER@", check_pages.FOOTER)
    (ROOT / "vb/README.md").write_text(head + table + "\n" + secs + tail)


main()
