"""Check .github/workflows/npm.yml: only a tag run publishes, and a manual run is a dry run.

Rules: a `npm publish` without --dry-run must sit in a step or job that a tag run gates;
the publish job needs `environment: npm`; the tag pattern is npm-v*; a tag run must
check the tag against the package version; every action is pinned by a full 40-character
commit sha. Standard library only.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

PUBLISH = re.compile(r"\bnpm\s+publish\b")
JOB = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
STEP = re.compile(r"^(\s*)-\s")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"^[\w.-]+/[\w.-]+(/[\w./-]+)?@[0-9a-f]{40}$")
TAG_GATE = (
    "github.ref_type == 'tag'",
    "github.event_name == 'push'",
    "github.event_name != 'workflow_dispatch'",
)
VERSION_CHECK = re.compile(r'"\$\{GITHUB_REF_NAME\}"\s*!=\s*"npm-v\$\{v\}"')
DISPATCH = re.compile(r"^  workflow_dispatch:\s*$")
TAGS = re.compile(r"^\s*tags:")
TAG_VALUE = re.compile(r"\"([^\"]*)\"|'([^']*)'")
JOB_IF = re.compile(r"^    if:")
STEP_IF = re.compile(r"^\s*(-\s+)?if:")
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$")
VERSION_READ = re.compile(r'require\("\./wasm/js/package\.json"\)\.version')


def check_triggers(lines: list[str]) -> list[tuple[int, str]]:
    """Check the workflow_dispatch trigger and that every tag pattern is npm-v*."""
    errors: list[tuple[int, str]] = []
    if not any(DISPATCH.match(line) for line in lines):
        errors.append((1, "workflow_dispatch trigger is missing"))
    found_tags = False
    for number, line in enumerate(lines, 1):
        if not TAGS.match(line):
            continue
        found_tags = True
        values = [a or b for a, b in TAG_VALUE.findall(line.split("tags:", 1)[1])]
        if not values:
            errors.append((number, "tag pattern must be npm-v*, found none"))
        errors.extend(
            (number, f"tag pattern must be npm-v*, found {value}")
            for value in values
            if value != "npm-v*"
        )
    if not found_tags:
        errors.append((1, "no tag trigger: the tag pattern must be npm-v*"))
    return errors


def job_spans(lines: list[str]) -> list[tuple[int, int, str]]:
    """Return (start, end, name) for each job below the jobs: key."""
    jobs_line = next((n for n, line in enumerate(lines) if line.startswith("jobs:")), None)
    if jobs_line is None:
        return []
    starts = [
        (number, match.group(1))
        for number, line in enumerate(lines)
        if number > jobs_line and (match := JOB.match(line))
    ]
    ends = [start for start, _ in starts[1:]] + [len(lines)]
    return [(start, end, name) for (start, name), end in zip(starts, ends, strict=True)]


def step_bounds(lines: list[str], start: int, end: int, number: int) -> tuple[int, int]:
    """Return the first and last line index of the step that holds line number."""
    step_start, step_indent = start, None
    for back in range(number, start - 1, -1):
        step = STEP.match(lines[back])
        if step:
            step_start, step_indent = back, len(step.group(1))
            break
    if step_indent is not None:
        for forward in range(step_start + 1, end):
            nxt = STEP.match(lines[forward])
            if nxt and len(nxt.group(1)) <= step_indent:
                return step_start, forward
    return step_start, end


def publish_errors(lines: list[str], start: int, end: int, name: str) -> list[tuple[int, str]]:
    """Check each npm publish line of one job that is not a dry run."""
    errors: list[tuple[int, str]] = []
    job_if = " ".join(line for line in lines[start:end] if JOB_IF.match(line))
    has_environment = any(ENVIRONMENT.match(row) for row in lines[start:end])
    for number in range(start, end):
        line = lines[number]
        if line.lstrip().startswith("#") or not PUBLISH.search(line) or "--dry-run" in line:
            continue
        step_start, step_end = step_bounds(lines, start, end, number)
        step_if = " ".join(row for row in lines[step_start:step_end] if STEP_IF.match(row))
        condition = job_if + " " + step_if
        if not any(gate in condition for gate in TAG_GATE):
            errors.append(
                (number + 1, f"npm publish without --dry-run can run on workflow_dispatch (job {name})")
            )
        if not has_environment:
            errors.append((number + 1, f"publish has no environment: npm (job {name})"))
    return errors


def version_errors(text: str) -> list[tuple[int, str]]:
    """Check that a tag run compares the tag with the package.json version."""
    errors: list[tuple[int, str]] = []
    if not VERSION_READ.search(text) or not VERSION_CHECK.search(text):
        errors.append(
            (1, "tag/version check is missing: tag must equal npm-v plus package.json version")
        )
    if "npm publish --dry-run" not in text:
        errors.append((1, "a manual run must run npm publish --dry-run"))
    return errors


def pin_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Check that every uses: line names a 40-character commit sha."""
    errors: list[tuple[int, str]] = []
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not PINNED.match(match.group(1)):
            value = match.group(1)
            errors.append((number, f"action is not pinned by a 40-character sha: {value}"))
    return errors


def check(text: str) -> list[tuple[int, str]]:
    """Return a list of (line_number, message); empty when the workflow passes."""
    lines = text.splitlines()
    errors = check_triggers(lines)
    for start, end, name in job_spans(lines):
        errors.extend(publish_errors(lines, start, end, name))
    errors.extend(version_errors(text))
    errors.extend(pin_errors(lines))
    return errors


GOOD = """# npm workflow test file
name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag matches the package version
        if: github.ref_type == 'tag'
        run: |
          v="$(node -p 'require("./wasm/js/package.json").version')"
          if [ "${GITHUB_REF_NAME}" != "npm-v${v}" ]; then
            echo "::error::tag does not match" >&2
            exit 1
          fi
      - name: Dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: github.ref_type == 'tag'
        with:
          name: npm-package
          path: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

PUBLISH_GATE = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
CHECK_LINE = 'if [ "${GITHUB_REF_NAME}" != "npm-v${v}" ]; then'
CHECKOUT = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"

MUTANTS = [
    (
        "publish without a tag gate can run on workflow_dispatch",
        GOOD.replace(PUBLISH_GATE, ""),
        "can run on workflow_dispatch",
    ),
    (
        "publish job without environment npm",
        GOOD.replace("    environment: npm\n", ""),
        "no environment: npm",
    ),
    (
        "tag pattern not npm-v*",
        GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'),
        "tag pattern must be npm-v*",
    ),
    (
        "tag/version check missing",
        GOOD.replace(CHECK_LINE, "if false; then"),
        "tag/version check is missing",
    ),
    (
        "action not pinned by sha",
        GOOD.replace(CHECKOUT, "actions/checkout@v4"),
        "not pinned by a 40-character sha",
    ),
]


def self_test() -> int:
    """Run the good file and each mutant; return 0 when all cases behave."""
    failures: list[str] = []
    found = check(GOOD)
    if found:
        failures.append(f"good file failed: {found}")
    for label, text, expected in MUTANTS:
        found = check(text)
        matches = [(n, m) for n, m in found if expected in m]
        if not matches:
            failures.append(f"{label}: expected '{expected}', got {found}")
        elif not all(isinstance(n, int) and n > 0 for n, _ in matches):
            failures.append(f"{label}: no line number")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow: self-test: {failure}", file=sys.stderr)
        return 1
    print(f"check_npm_workflow: self-test passed ({len(MUTANTS)} failure cases and one good file)")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named on the command line."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    errors = check(Path(path).read_text(encoding="utf-8"))
    for number, message in errors:
        print(f"{path}:{number}: npm workflow: {message}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
