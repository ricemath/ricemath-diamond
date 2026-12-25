"""Bibliography register check and writer (standard library only).

python3 -I tools/bibliography.py --check   fail when the register is wrong or a written file differs
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           "# References" parts, the Sources lines and the README line
Options for tests: --root DIR (repository root), --src FILE (a covered source file; repeatable).
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

COVERED = [
    "src/batch/kernel.rs", "src/bounds.rs", "src/choi.rs", "src/complex.rs", "src/discrim.rs",
    "src/eigen.rs", "src/norms.rs", "src/pauli.rs", "src/twirl.rs", "src/unitary.rs", "src/witness.rs",
]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {"direct": "read directly", "via": "taken from another work that was read", "none": "not read"}
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")
MARK = "**Sources:**"


def public_functions(root, files):
    """Return {name: (file, line index)} for each public function of the files."""
    found = {}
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


def load(root):
    def toml(rel):
        p = root / rel
        return tomllib.loads(p.read_text()) if p.exists() else {}

    def lines(rel):
        p = root / rel
        return [x for x in p.read_text().split("\n") if x.strip()] if p.exists() else []

    works = toml("docs/bibliography/works.toml")
    funcs = toml("docs/bibliography/functions.toml")
    gaps = {}
    for x in lines("docs/missing-citations.txt"):
        name, _, reason = x.partition("\t")
        gaps[name] = reason
    first = {x.strip() for x in lines("docs/bibliography/first-gaps.txt")}
    return works, funcs, gaps, first


def lookup(funcs, name):
    if name in funcs:
        return name
    if "::" in name and name.split("::")[0] + "::*" in funcs:
        return name.split("::")[0] + "::*"
    return None


def headings(root, target):
    """True when docs/methods/<module>.md#<heading> exists."""
    rel, _, anchor = target.partition("#")
    p = root / rel
    if not rel.startswith("docs/methods/") or not anchor or not p.exists():
        return None
    for line in p.read_text().split("\n"):
        m = re.match(r"#+\s+(.*?)\s*$", line)
        if m and re.sub(r"[^a-z0-9_ -]", "", m.group(1).lower()).replace(" ", "-") == anchor:
            return p.read_text()
    return None


def complete(root, key, entry, funcs, seen=()):
    kind = entry.get("kind")
    if kind == "same-as":
        of = lookup(funcs, entry.get("of", ""))
        return of is not None and of not in seen and complete(root, of, funcs[of], funcs, seen + (key,))
    if kind in ("definition", "derived"):
        text = headings(root, entry.get("method", ""))
        if text is None:
            return False
        return kind == "definition" or "Derivation:" in text
    refs = entry.get("refs", [])
    return any(r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing") for r in refs)


def check(root, files):
    works, funcs, gaps, first = load(root)
    errs = []
    pub = public_functions(root, files)
    for name in pub:
        key = lookup(funcs, name)
        if key is None and name not in gaps:
            errs.append(f"{name}: no entry in docs/bibliography/functions.toml; add [\"{name}\"] or list it in docs/missing-citations.txt")
    for key, e in funcs.items():
        base = key.split("::")[0] + "::" if key.endswith("::*") else key
        if key.endswith("::*"):
            exists = any(n.startswith(base) for n in pub)
        else:
            exists = key in pub
        if not exists:
            errs.append(f"{key}: no such public function in src/; remove the entry")
            continue
        if e.get("kind") not in KINDS:
            errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as":
            if lookup(funcs, e.get("of", "")) is None:
                errs.append(f"{key}: same-as needs `of` = a function with an entry")
        elif headings(root, e.get("method", "")) is None:
            errs.append(f"{key}: method heading missing; write docs/methods/<module>.md and set method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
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
                errs.append(f"{key}: ref {w}: a direct or via ref needs a locator that was read; write it or set read = \"none\"")
        done = complete(root, key, e, funcs)
        for n in pub:
            if lookup(funcs, n) == key:
                if done and n in gaps:
                    errs.append(f"{n}: complete, so remove it from docs/missing-citations.txt")
                if not done and n not in gaps:
                    errs.append(f"{n}: not complete; add `{n}<TAB>reason` to docs/missing-citations.txt or finish its ref or section")
    for n in gaps:
        if n not in first:
            errs.append(f"{n}: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt; the gap list only gets shorter")
        if n not in pub:
            errs.append(f"{n}: in docs/missing-citations.txt but no such public function in src/")
    for n in first:
        if n not in pub:
            errs.append(f"{n}: in first-gaps.txt but no such public function in src/")
    errs.extend(check_specs(root, works, funcs))
    for rel, text in generate(root, files).items():
        p = root / rel
        if not p.exists() or p.read_text() != text:
            errs.append(f"{rel}: differs from what `python3 -I tools/bibliography.py --write` gives; run it")
    return errs


def check_specs(root, works, funcs):
    """A spec citation with `work:` names a work, and its read is not above the register."""
    errs = []
    top = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            top[r.get("work")] = max(top.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    for p in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        blocks = re.split(r"\n  - source:", p.read_text())[1:]
        for b in blocks:
            w = re.search(r"^\s+work:\s*(\S+)", b, re.M)
            r = re.search(r"^\s+read:\s*(\w+)", b, re.M)
            if not w:
                continue
            if w.group(1) not in works:
                errs.append(f"{p.name}: citation names work {w.group(1)!r} that is not in works.toml")
            elif r and RANK.get(r.group(1), 0) > top.get(w.group(1), 0):
                errs.append(f"{p.name}: read {r.group(1)} of {w.group(1)} is more than the register says")
    return errs


def short(work):
    a = work.get("authors", ["?"])
    first = a[0].split(",")[0]
    return f"{first} et al." if len(a) > 1 else first


def cite(key, work):
    bits = [short(work), f"({work.get('year', 'n.d.')})", work.get("title", key)]
    return " ".join(bits)


def ref_lines(name, entry, funcs, works, gaps):
    out = []
    if entry.get("kind") == "same-as":
        out.append(f"Same method as `{entry['of']}`; see its references.")
        return out
    out.append(f"Method: `{entry['method']}`.")
    if not entry.get("refs"):
        out.append("No outside source: the method is a definition or is derived in this repository.")
    for r in entry.get("refs", []):
        w = works.get(r["work"], {})
        how = READ_WORDS[r["read"]]
        if r["read"] == "via":
            how += f" ({r.get('via')})"
        out.append(f"{cite(r['work'], w)}; role: {r['role']}; locator: {r.get('locator', 'missing')}; {how}.")
    if name in gaps:
        out.append(f"Open gap: {gaps[name]}.")
    return out


def generate(root, files):
    works, funcs, gaps, _ = load(root)
    pub = public_functions(root, files)
    out = {}
    out["docs/bibliography/works.bib"] = bib(works)
    users = {}
    for key, e in funcs.items():
        for r in e.get("refs", []):
            users.setdefault(r["work"], []).append((key, r))
    md = ["# Bibliography", "", "Each work that a public function cites, the functions that use it and what was read.",
          "A work that was not read stays `read: none` and its function stays in the gap list until it is closed.", ""]
    for k, w in works.items():
        md.append(f"## {k}")
        md.append("")
        md.append(f"{', '.join(w.get('authors', []))} ({w.get('year', 'n.d.')}). {w.get('title', '')}. Kind: {w.get('kind')}. Checked: {w.get('checked', 'no')}.")
        md.append("")
        for key, r in users.get(k, []):
            md.append(f"- `{key}`: {r['role']}, locator {r.get('locator', 'missing')}, {READ_WORDS[r['read']]}.")
        if not users.get(k):
            md.append("- No function cites this work yet.")
        md.append("")
    out["docs/pages/bibliography.md"] = "\n".join(md)
    total = len(pub)
    ncomplete = sum(1 for n in pub if n not in gaps and lookup(funcs, n))
    out["README.md"] = readme_line(root, f"{MARK} {ncomplete} of {total} public functions in the covered modules have a complete source and method; "
                                   f"{len(gaps)} are open gaps. See [the bibliography](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/bibliography.md) and [the gap list](https://github.com/ricemath/ricemath-diamond/blob/main/docs/missing-citations.txt).")
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        out["docs/pages/functions.md"] = functions_page(fp.read_text(), funcs, works, gaps)
    by_file = {}
    for n, (rel, i) in pub.items():
        k = lookup(funcs, n)
        if k:
            by_file.setdefault(rel, []).append((i, n, funcs[k]))
    for rel, items in by_file.items():
        lines = (root / rel).read_text().split("\n")
        for i, n, e in sorted(items, reverse=True):
            lines = put_references(lines, i, ref_lines(n, e, funcs, works, gaps))
        out[rel] = "\n".join(lines)
    return out


def bib(works):
    out = []
    for k, w in works.items():
        typ = {"paper": "article", "book": "book", "report": "techreport", "web": "misc"}.get(w.get("kind"), "misc")
        out.append(f"@{typ}{{{k},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + w.get("title", "") + "},")
        out.append(f"  year = {{{w.get('year', '')}}},")
        for f in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if f in w:
                out.append(f"  {'journal' if f == 'container' else f} = {{{w[f]}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def readme_line(root, line):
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


def functions_page(text, funcs, works, gaps):
    ls = text.split("\n")
    ls = [x for x in ls if not x.startswith(MARK)]
    out = []
    names = []
    for i, x in enumerate(ls):
        m = re.match(r"###\s+`?([A-Za-z0-9_]+)`?\s*$", x)
        names.append(m.group(1) if m else None)
    cur = None
    for i, x in enumerate(ls):
        nxt_head = x.startswith("## ") or x.startswith("### ")
        if nxt_head and cur:
            out = out_trim(out)
            out += [line_for(cur, funcs, works, gaps), ""]
            cur = None
        if names[i]:
            k = lookup(funcs, names[i])
            cur = names[i] if k else None
        out.append(x)
    if cur:
        out = out_trim(out)
        out += ["", line_for(cur, funcs, works, gaps)]
    return "\n".join(out)


def out_trim(out):
    while out and not out[-1].strip():
        out.pop()
    return out + [""]


def line_for(name, funcs, works, gaps):
    e = funcs[lookup(funcs, name)]
    if e.get("kind") == "same-as":
        return f"{MARK} same method as `{e['of']}`."
    parts = [f"[method]({e['method'].replace('docs/', '../', 1)})"]
    for r in e.get("refs", []):
        parts.append(f"{short(works.get(r['work'], {}))} ({READ_WORDS[r['read']]})")
    s = f"{MARK} " + "; ".join(parts) + "."
    if name in gaps:
        s += " Open gap: " + gaps[name] + "."
    return s


def put_references(lines, i, body):
    j = i - 1
    skip = 0
    while j >= 0 and not lines[j].lstrip().startswith("///") and lines[j].strip() and skip < 8 and not lines[j].startswith("}"):
        j -= 1
        skip += 1
    if j < 0 or not lines[j].lstrip().startswith("///"):
        return lines
    end = j
    start = j
    while start - 1 >= 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    ind = re.match(r"\s*", lines[end]).group(0)
    doc = lines[start:end + 1]
    for k, x in enumerate(doc):
        if x.strip() == "/// # References":
            doc = doc[:k]
            while doc and doc[-1].strip() == "///":
                doc.pop()
            break
    doc += [ind + "///", ind + "/// # References", ind + "///"] + [ind + "/// - " + b for b in body]
    return lines[:start] + doc + lines[end + 1:]


def main(argv):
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
