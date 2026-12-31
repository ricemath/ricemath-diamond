"""Write and check the f32 and exact ratio forms of public functions.

Usage: python3 -I tools/gen_number_forms.py --write MODULE..., --check [--complete], or --join.
The module lists are edited by people; generated Rust files are not.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = ["function", "f64", "f32", "uncertain", "ratio", "integer", "formula", "example", "reason"]
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return Rust modules that contain public functions."""
    result = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        name = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if name in {"lib", "number"} or "generated/" in name:
            continue
        if FUNCTION.search(path.read_text(encoding="utf-8")):
            result.append(name)
    return result


def expected(module: str) -> str:
    """Build the current module list from its public function declarations."""
    path = ROOT / f"src/{module}.rs"
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    names = [name for name in FUNCTION.findall(text) if not FORM.search(name)]
    old_path = LISTS / f"{module}.tsv"
    old = {}
    if old_path.is_file():
        for line in old_path.read_text(encoding="utf-8").splitlines()[1:]:
            if line and not line.startswith("#"):
                cells = line.split("\t")
                if len(cells) == len(COLUMNS):
                    old[cells[0]] = cells
    rows = []
    for name in names:
        row = old.get(name, [name, "yes", "-", "-", "-", "-", "", "", "no real number"])
        row[0] = name
        rows.append("\t".join(row) + "\n")
    notes = ""
    if old_path.is_file():
        notes = "".join(
            line + "\n"
            for line in old_path.read_text(encoding="utf-8").splitlines()[1:]
            if line.startswith("#")
        )
    return HEAD + notes + "".join(rows)


def main() -> None:
    """Run the requested list operation."""
    args = sys.argv[1:]
    if args and args[0] == "--write" and len(args) > 1:
        for module in args[1:]:
            path = LISTS / f"{module}.tsv"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected(module), encoding="utf-8")
    elif args == ["--join"]:
        out = "module\t" + HEAD
        for module in modules():
            path = LISTS / f"{module}.tsv"
            if path.is_file():
                out += "".join(
                    module + "\t" + line + "\n"
                    for line in path.read_text(encoding="utf-8").splitlines()[1:]
                    if line and not line.startswith("#")
                )
        JOINED.write_text(out, encoding="utf-8")
    elif args in (["--check"], ["--check", "--complete"], ["--complete", "--check"]):
        complete = "--complete" in args
        listed = (
            sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
            if LISTS.is_dir()
            else []
        )
        missing = [module for module in modules() if module not in listed]
        errors = (
            [
                f"{module}: no docs/number-forms/{module}.tsv; run --write {module}"
                for module in missing
            ]
            if complete
            else []
        )
        for module in listed:
            path = LISTS / f"{module}.tsv"
            if path.read_text(encoding="utf-8") != expected(module):
                errors.append(
                    f"{path.relative_to(ROOT)}: is old; run "
                    f"tools/gen_number_forms.py --write {module}"
                )
            errors.extend(
                f"{path.relative_to(ROOT)}: replace the `?`"
                for line in expected(module).splitlines()
                if "?" in line.split("\t")
            )
        if JOINED.is_file() and JOINED.read_text(encoding="utf-8") != "module\t" + HEAD + "".join(
            "".join(
                m + "\t" + line + "\n"
                for line in (LISTS / f"{m}.tsv").read_text(encoding="utf-8").splitlines()[1:]
                if line and not line.startswith("#")
            )
            for m in listed
        ):
            errors.append("docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join")
        if errors:
            sys.exit("\n".join(errors))
        print(
            f"number forms: ok, {len(listed)} modules; without a list: "
            f"{' '.join(missing) or 'none'}"
        )
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
