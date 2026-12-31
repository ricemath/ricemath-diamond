#!/usr/bin/env python3
"""Require usage, examples, related items and fallible-function errors in rustdoc."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)")
LITERAL = re.compile(
    r'//[^\n]*|/\*|(?:b?r)(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|b?"(?:\\.|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)


def mask_noncode(source: str) -> str:
    """Blank comments and literals, preserving offsets and line numbers."""
    parts = []
    end = 0
    while match := LITERAL.search(source, end):
        parts.append(source[end:match.start()])
        stop = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and stop < len(source):
                token = re.search(r"/\*|\*/", source[stop:])
                if token is None:
                    stop = len(source)
                    break
                depth += 1 if token.group() == "/*" else -1
                stop += token.end()
        parts.append(re.sub(r"[^\n]", " ", source[match.start():stop]))
        end = stop
    parts.append(source[end:])
    return "".join(parts)


def preceding_docs(lines: list[str], code: list[str], line: int) -> list[str]:
    """Read the preceding /// block, allowing attributes between it and the item."""
    docs = []
    depth = 0
    for index in range(line - 1, -1, -1):
        text = lines[index].strip()
        masked = code[index].strip()
        if text.startswith("///") and not text.startswith("////") and depth == 0:
            docs.append(text[3:].lstrip())
        elif depth or masked.endswith("]"):
            depth += masked.count("]") - masked.count("[")
        elif text:
            break
    return list(reversed(docs))


def sections(docs: list[str]) -> set[str]:
    """Collect level-one headings outside Markdown code fences."""
    found = set()
    fence = ""
    for line in docs:
        marker = re.match(r"\s*(`{3,}|~{3,})", line)
        if marker:
            token = marker.group(1)
            if not fence:
                fence = token
            elif token[0] == fence[0] and len(token) >= len(fence):
                fence = ""
        elif not fence:
            heading = re.fullmatch(r"#\s+(.+?)(?:\s+#+)?\s*", line)
            if heading:
                found.add(heading.group(1))
    return found


def returns_result(signature: str) -> bool:
    """Inspect the return type after the function's balanced parameter list."""
    angles = 0
    parens = 0
    for index, char in enumerate(signature):
        if char == "<" and not parens:
            angles += 1
        elif char == ">" and not parens and signature[index - 1:index] != "-":
            angles -= 1
        elif char == "(" and angles == 0:
            parens += 1
        elif char == ")" and angles == 0:
            parens -= 1
            if parens == 0:
                return bool(re.match(r"\s*->\s*(?:\w+::)*Result\b", signature[index + 1:]))
    return False


def check_source(source: str, path: str) -> list[str]:
    """Return file:line diagnostics for public fn items with missing sections."""
    masked = mask_noncode(source)
    lines, code = source.splitlines(), masked.splitlines()
    faults = []
    for match in FUNCTION.finditer(masked):
        line = masked.count("\n", 0, match.start())
        signature = re.split(r"[;{]", masked[match.end():], maxsplit=1)[0]
        required = ["Usage", "Examples", "See also"]
        if returns_result(signature):
            required.append("Errors")
        headings = sections(preceding_docs(lines, code, line))
        missing = [f"# {name}" for name in required if name not in headings]
        if missing:
            faults.append(f"{path}:{line + 1}: {match.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check every Rust source file in the crate; return one on missing sections."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # tools/gen_number_forms.py writes the documentation of src/generated/ from the plain function.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        faults.extend(check_source(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT))))
    for fault in faults:
        print(fault)
    if not faults:
        print("public function rustdoc sections: ok")
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
