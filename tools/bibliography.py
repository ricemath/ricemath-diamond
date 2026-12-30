"""Bibliography register check and writer (standard library only).

python3 -I tools/bibliography.py --check   fail when the register is wrong or a written file differs
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           "# References" parts, Sources lines, README line
Options for tests: --root DIR (repository root), --src FILE (a covered source file; repeatable).
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

COVERED = [
    "src/batch/kernel.rs", "src/bounds.rs", "src/choi.rs", "src/complex.rs", "src/discrim.rs",
    "src/eigen.rs", "src/norms.rs", "src/pauli.rs", "src/twirl.rs", "src/unitary.rs",
    "src/witness.rs",
]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "taken from another work that was read",
    "none": "not read",
}
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")
MARK = "**Sources:**"
SITE = "https://github.com/ricemath/ricemath-diamond/blob/main/"
Register = tuple[dict[str, Any], dict[str, Any], dict[str, str], set[str]]


def public_functions(root: Path, files: list[str]) -> dict[str, tuple[str, int]]:
    """Return {name: (file, line index)} for each public function of the files."""
    found: dict[str, tuple[str, int]] = {}
    for rel in files:
        path = root / rel
        if not path.exists():
            continue
        owner = None
        for i, line in enumerate(path.read_text().split("\n")):
            if line.startswith("}"):
                owner = None
            m = IMPL.match(line)
            if m:
                owner = m.group(1)
            m = PUB_FN.match(line)
            if m and not line.lstrip().startswith("//"):
                prefix = owner + "::" if owner and line.startswith(" ") else ""
                found[prefix + m.group(1)] = (rel, i)
    return found


def load(root: Path) -> Register:
    """Read the register files: works, functions, the gap list and the first gap names."""

    def toml(rel: str) -> dict[str, Any]:
        p = root / rel
        return tomllib.loads(p.read_text()) if p.exists() else {}

    def lines(rel: str) -> list[str]:
        p = root / rel
        return [x for x in p.read_text().split("\n") if x.strip()] if p.exists() else []

    gaps = {}
    for x in lines("docs/missing-citations.txt"):
        name, _, reason = x.partition("\t")
        gaps[name] = reason
    first = {x.strip() for x in lines("docs/bibliography/first-gaps.txt")}
    works = toml("docs/bibliography/works.toml")
    return works, toml("docs/bibliography/functions.toml"), gaps, first


def lookup(funcs: dict[str, Any], name: str) -> str | None:
    """Return the register key that covers a function name, or None."""
    if name in funcs:
        return name
    if "::" in name and name.split("::", 1)[0] + "::*" in funcs:
        return name.split("::", 1)[0] + "::*"
    return None


def method_text(root: Path, target: str) -> str | None:
    """Return the text of docs/methods/<module>.md when the heading of `target` exists."""
    rel, _, anchor = target.partition("#")
    p = root / rel
    if not rel.startswith("docs/methods/") or not anchor or not p.exists():
        return None
    text = p.read_text()
    for line in text.split("\n"):
        m = re.match(r"#+\s+(.*?)\s*$", line)
        if m and re.sub(r"[^a-z0-9_ -]", "", m.group(1).lower()).replace(" ", "-") == anchor:
            return text
    return None


def complete(root: Path, entry: dict[str, Any], funcs: dict[str, Any], seen: int = 0) -> bool:
    """Return True when the entry meets the rule of a complete function."""
    kind = entry.get("kind")
    if kind == "same-as":
        of = lookup(funcs, entry.get("of", ""))
        return of is not None and seen < len(funcs) and complete(root, funcs[of], funcs, seen + 1)
    if kind in ("definition", "derived"):
        text = method_text(root, entry.get("method", ""))
        return text is not None and (kind == "definition" or "Derivation:" in text)
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in entry.get("refs", [])
    )


def check_refs(key: str, entry: dict[str, Any], works: dict[str, Any]) -> list[str]:
    """Check the refs of one entry."""
    errs = []
    for r in entry.get("refs", []):
        w = r.get("work")
        if w not in works:
            errs.append(f"{key}: ref names work {w!r} that is not in works.toml; add it")
        if r.get("read") not in READS:
            errs.append(f"{key}: ref {w}: read must be direct, via or none")
        if r.get("role") not in ROLES:
            errs.append(f"{key}: ref {w}: role must be one of {sorted(ROLES)}")
        if r.get("read") == "via" and r.get("via") not in works:
            errs.append(f"{key}: ref {w}: read is via, so `via` must name the work that was read")
        if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
            errs.append(
                f"{key}: ref {w}: a direct or via ref needs a locator that was read; "
                'write it or set read = "none"'
            )
    return errs


def check_entry(root: Path, key: str, entry: dict[str, Any], works: dict[str, Any],
                funcs: dict[str, Any]) -> list[str]:
    """Check kind, method heading and refs of one entry."""
    errs = []
    if entry.get("kind") not in KINDS:
        errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
    if entry.get("kind") == "same-as":
        if lookup(funcs, entry.get("of", "")) is None:
            errs.append(f"{key}: same-as needs `of` = a function with an entry")
    elif method_text(root, entry.get("method", "")) is None:
        errs.append(
            f"{key}: method heading missing; write docs/methods/<module>.md and set "
            'method = "docs/methods/<module>.md#<heading>"'
        )
    return errs + check_refs(key, entry, works)


def check_gaps(root: Path, pub: dict[str, tuple[str, int]], reg: Register) -> list[str]:
    """Check each public function against the gap list, and the gap list against first-gaps."""
    funcs, gaps, first = reg[1], reg[2], reg[3]
    errs = []
    for name in pub:
        key = lookup(funcs, name)
        if key is None:
            if name not in gaps:
                errs.append(
                    f'{name}: no entry in docs/bibliography/functions.toml; add ["{name}"] '
                    "or list it in docs/missing-citations.txt"
                )
            continue
        done = complete(root, funcs[key], funcs)
        if done and name in gaps:
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if not done and name not in gaps:
            errs.append(
                f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt "
                "or finish its ref or section"
            )
    for n in gaps:
        if n not in first:
            errs.append(
                f"{n}: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt; "
                "the gap list only gets shorter"
            )
        if n not in pub:
            errs.append(f"{n}: in docs/missing-citations.txt but no such public function in src/")
    errs += [f"{n}: in first-gaps.txt but not a public function in src/" for n in first - set(pub)]
    return errs


def check_specs(root: Path, works: dict[str, Any], funcs: dict[str, Any]) -> list[str]:
    """Check that a spec citation with `work:` names a work and reads no more than the register."""
    errs = []
    top: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            top[r.get("work")] = max(top.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    specs = sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []
    for p in specs:
        for b in re.split(r"\n  - source:", p.read_text())[1:]:
            w = re.search(r"^\s+work:\s*(\S+)", b, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\w+)", b, re.MULTILINE)
            if not w:
                continue
            if w.group(1) not in works:
                errs.append(f"{p.name}: citation names work {w.group(1)!r}, not in works.toml")
            elif r and RANK.get(r.group(1), 0) > top.get(w.group(1), 0):
                errs.append(f"{p.name}: read {r.group(1)} of {w.group(1)} is above the register")
    return errs


def check(root: Path, files: list[str]) -> list[str]:
    """Return every fault of the register and of the written files."""
    reg = load(root)
    works, funcs = reg[0], reg[1]
    pub = public_functions(root, files)
    errs = check_gaps(root, pub, reg)
    for key, e in funcs.items():
        prefix = key[:-1] if key.endswith("::*") else None
        if (prefix and any(n.startswith(prefix) for n in pub)) or key in pub:
            errs += check_entry(root, key, e, works, funcs)
        else:
            errs.append(f"{key}: no such public function in src/; remove the entry")
    errs += check_specs(root, works, funcs)
    for rel, text in generate(root, files).items():
        p = root / rel
        if not p.exists() or p.read_text() != text:
            errs.append(
                f"{rel}: differs from what `python3 -I tools/bibliography.py --write` gives; "
                "run it"
            )
    return errs


def short(work: dict[str, Any]) -> str:
    """Return the first author, with et al. when there are more."""
    a = work.get("authors", ["?"])
    first = a[0].split(",")[0]
    return f"{first} et al." if len(a) > 1 else first


def cite(key: str, work: dict[str, Any]) -> str:
    """Return a short citation of a work."""
    return f"{short(work)} ({work.get('year', 'n.d.')}) {work.get('title', key)}"


def ref_lines(name: str, entry: dict[str, Any], works: dict[str, Any],
              gaps: dict[str, str]) -> list[str]:
    """Return the lines of the rustdoc References part of one function."""
    if entry.get("kind") == "same-as":
        return [f"Same method as `{entry['of']}`; see its references."]
    out = [f"Method: `{entry['method']}`."]
    if not entry.get("refs"):
        out.append("No outside source: the method is a definition or is derived here.")
    for r in entry.get("refs", []):
        how = READ_WORDS[r["read"]] + (f" ({r.get('via')})" if r["read"] == "via" else "")
        out.append(
            f"{cite(r['work'], works.get(r['work'], {}))}; role: {r['role']}; "
            f"locator: {r.get('locator', 'missing')}; {how}."
        )
    if name in gaps:
        out.append(f"Open gap: {gaps[name]}.")
    return out


def work_page(works: dict[str, Any], funcs: dict[str, Any]) -> str:
    """Return the text of docs/pages/bibliography.md."""
    users: dict[str, list[tuple[str, dict[str, Any]]]] = {}
    for key, e in funcs.items():
        for r in e.get("refs", []):
            users.setdefault(r["work"], []).append((key, r))
    md = [
        "# Bibliography", "",
        "Each work that a public function cites, the functions that use it and what was read.",
        ("A work that was not read stays `read: none` and its function stays in the gap list "
         "until it is closed."), "",
    ]
    for k, w in works.items():
        md += [f"## {k}", ""]
        md += [
            (f"{', '.join(w.get('authors', []))} ({w.get('year', 'n.d.')}). "
             f"{w.get('title', '')}. Kind: {w.get('kind')}. Checked: {w.get('checked', 'no')}."),
            "",
        ]
        md += [
            f"- `{key}`: {r['role']}, locator {r.get('locator', 'missing')}, "
            f"{READ_WORDS[r['read']]}."
            for key, r in users.get(k, [])
        ] or ["- No function cites this work yet."]
        md.append("")
    return "\n".join(md)


def generate(root: Path, files: list[str]) -> dict[str, str]:
    """Return {relative path: text} for every file that --write makes."""
    works, funcs, gaps, _ = load(root)
    pub = public_functions(root, files)
    total = len(pub)
    done = sum(1 for n in pub if n not in gaps and lookup(funcs, n))
    out = {"docs/bibliography/works.bib": bib(works),
           "docs/pages/bibliography.md": work_page(works, funcs)}
    out["README.md"] = readme_line(
        root,
        f"{MARK} {done} of {total} public functions in the covered modules have a complete "
        f"source and method; {len(gaps)} are open gaps. See [the bibliography]"
        f"({SITE}docs/pages/bibliography.md) and [the gap list]({SITE}docs/missing-citations.txt).",
    )
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        out["docs/pages/functions.md"] = functions_page(fp.read_text(), funcs, works, gaps)
    by_file: dict[str, list[tuple[int, str, dict[str, Any]]]] = {}
    for n, (rel, i) in pub.items():
        k = lookup(funcs, n)
        if k:
            by_file.setdefault(rel, []).append((i, n, funcs[k]))
    for rel, items in by_file.items():
        lines = (root / rel).read_text().split("\n")
        for i, n, e in sorted(items, reverse=True):
            lines = put_references(lines, i, ref_lines(n, e, works, gaps))
        out[rel] = "\n".join(lines)
    return out


def bib(works: dict[str, Any]) -> str:
    """Return the BibTeX text of the works."""
    types = {"paper": "article", "book": "book", "report": "techreport", "web": "misc"}
    out = []
    for k, w in works.items():
        out.extend((
            f"@{types.get(w.get('kind'), 'misc')}{{{k},",
            "  author = {" + " and ".join(w.get("authors", [])) + "},",
        ))
        out.extend((
            "  title = {" + w.get("title", "") + "},",
            f"  year = {{{w.get('year', '')}}},",
        ))
        out += [
            f"  {'journal' if f == 'container' else f} = {{{w[f]}}},"
            for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")
            if f in w
        ]
        out += ["}", ""]
    return "\n".join(out)


def readme_line(root: Path, line: str) -> str:
    """Return the README text with the one Sources line before the Install heading."""
    p = root / "README.md"
    if not p.exists():
        return line + "\n"
    ls = p.read_text().split("\n")
    while any(x.startswith(MARK) for x in ls):
        k = next(i for i, x in enumerate(ls) if x.startswith(MARK))
        del ls[k:k + 2]
    at = next((i for i, x in enumerate(ls) if x.startswith("## Install")), len(ls))
    ls[at:at] = [line, ""]
    return "\n".join(ls)


def functions_page(text: str, funcs: dict[str, Any], works: dict[str, Any],
                   gaps: dict[str, str]) -> str:
    """Return the functions page with one Sources line at the end of each function section."""
    ls = [x for x in text.split("\n") if not x.startswith(MARK)]
    out: list[str] = []
    cur = None
    for x in ls:
        if x.startswith(("## ", "### ")) and cur:
            out = [*trim(out), line_for(cur, funcs, works, gaps), ""]
            cur = None
        m = re.match(r"###\s+`?([A-Za-z0-9_]+)`?\s*$", x)
        if m:
            cur = m.group(1) if lookup(funcs, m.group(1)) else None
        out.append(x)
    if cur:
        out = [*trim(out), "", line_for(cur, funcs, works, gaps)]
    return "\n".join(out)


def trim(out: list[str]) -> list[str]:
    """Drop trailing blank lines, then add one."""
    while out and not out[-1].strip():
        out.pop()
    return [*out, ""]


def line_for(name: str, funcs: dict[str, Any], works: dict[str, Any], gaps: dict[str, str]) -> str:
    """Return the Sources line of one function."""
    e = funcs[lookup(funcs, name) or name]
    if e.get("kind") == "same-as":
        return f"{MARK} same method as `{e['of']}`."
    parts = [f"[method]({e['method'].replace('docs/', '../', 1)})"]
    parts += [
        f"{short(works.get(r['work'], {}))} ({READ_WORDS[r['read']]})" for r in e.get("refs", [])
    ]
    s = f"{MARK} " + "; ".join(parts) + "."
    return s + (f" Open gap: {gaps[name]}." if name in gaps else "")


def put_references(lines: list[str], i: int, body: list[str]) -> list[str]:
    """Put the References part at the end of the doc comment above the function at line i."""
    j = i - 1
    skip = 0
    while j >= 0 and not lines[j].lstrip().startswith("///") and lines[j].strip() and skip < 8:
        if lines[j].startswith("}"):
            return lines
        j -= 1
        skip += 1
    if j < 0 or not lines[j].lstrip().startswith("///"):
        return lines
    start = j
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    ind = lines[j][: len(lines[j]) - len(lines[j].lstrip())]
    doc = lines[start:j + 1]
    for k, x in enumerate(doc):
        if x.strip() == "/// # References":
            doc = doc[:k]
            while doc and doc[-1].strip() == "///":
                doc.pop()
            break
    doc += [ind + "///", ind + "/// # References", ind + "///"]
    doc += [ind + "/// - " + b for b in body]
    return lines[:start] + doc + lines[j + 1:]


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--src", action="append")
    a = ap.parse_args(argv)
    root = Path(a.root)
    files = a.src or COVERED
    if a.write == a.check:
        print("use exactly one of --check, --write", file=sys.stderr)
        return 2
    if a.write:
        for rel, text in generate(root, files).items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            if not p.exists() or p.read_text() != text:
                p.write_text(text)
        return 0
    errs = check(root, files)
    for e in errs:
        print("bibliography: " + e)
    if errs:
        return 1
    print("bibliography: register ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
