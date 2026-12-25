# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` is where the data were checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `"docs/methods/<module>.md#<heading>"`; `refs` = list of `{work, locator, read, via, role}`; `note`; and `of` for `same-as`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived`, `definition`, `algorithm`, `constants` or `same-as` (a bulk, `_u`, `_into` or typed form of the plain function `of`; no refs).
- `docs/methods/<module>.md`: a section for each function that is not `same-as`: what it calculates, the equation, the steps that the code does, the valid range and errors, and the derivation or the source. A `derived` function has a line `Derivation:` in its section.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names that were open at the start. The gap list may only get shorter.

## Complete

A function is complete when it is `definition` or `derived` with the definition or a full derivation in its section, or another kind with one ref that has a locator and `read` `direct` or `via`, or `same-as` a complete function. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list. Fitted coefficients cannot be derived.

## Commands

- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `**Sources:**` lines of `docs/pages/functions.md` and the line in `README.md`. Do not edit those files by hand.
- `python3 -I tools/bibliography.py --check` runs in `tools/gate.sh`. It fails, with the name and what to write, when a public function has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in `first-gaps.txt`; an entry names no function in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no locator; a spec citation with `work:` names no work or says more than the register; or a written file differs from what `--write` gives.

The covered source files are listed in `COVERED` in the tool. A new public function in one of them needs its entry and its method section (see `AGENTS.md`).
