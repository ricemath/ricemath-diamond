"""Gate check for GitHub workflow action pins. Offline: it never calls the network.

It fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
(the old pin aef6c9b6...), and when a `uses: owner/repo@<ref>` line has a ref that is not
40 lowercase hex characters.

Usage: python3 -I tools/check_action_pins.py [--self-test] [FILE ...]
With no FILE, every .github/workflows/*.yml is checked. Standard library only.
"""

import re
import sys
from pathlib import Path

# The pin for pypa/gh-action-pypi-publish that does not exist upstream; it must never come back.
OLD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
DENIED_PINS = {
    OLD_PYPI_PIN: (
        "commit does not exist; use v1.14.3 "
        "7245906fb61fa33a13554f9d5fb856fe61758086"
    ),
}

USES_LINE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
ACTION_REF = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[^@\s]*)?@(\S*)$")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings for one workflow file's text."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        match = USES_LINE.match(line)
        if not match:
            continue
        target = match.group(1)
        for pin, reason in DENIED_PINS.items():
            if target == pin:
                errors.append(f"{name}:{number}: denied action pin {pin} ({reason})")
        ref = ACTION_REF.match(target)
        if ref and not FULL_SHA.match(ref.group(1)):
            errors.append(
                f"{name}:{number}: action ref must be 40 lowercase hex characters: {target}"
            )
    return errors


def self_test() -> int:
    """Check the three self-test cases: a bad pin, a short sha and a correct file."""
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: " + OLD_PYPI_PIN + " # v1.14.3\n"
    )
    short_sha = "jobs:\n  x:\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5 # v7\n"
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    failures = []
    bad_errors = check_text("bad.yml", bad_pin)
    if len(bad_errors) != 1 or "bad.yml:4:" not in bad_errors[0]:
        failures.append(f"bad pin was not rejected at line 4: {bad_errors}")
    short_errors = check_text("short.yml", short_sha)
    if len(short_errors) != 1 or "short.yml:4:" not in short_errors[0]:
        failures.append(f"short sha was not rejected at line 4: {short_errors}")
    if check_text("good.yml", good):
        failures.append("correct file was rejected")
    if failures:
        for failure in failures:
            print(f"gate: ERROR: check_action_pins self-test: {failure}", file=sys.stderr)
        return 1
    print("check_action_pins self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the given workflow files; return the exit status."""
    if argv and argv[0] == "--self-test":
        return self_test()
    paths = [Path(arg) for arg in argv] or sorted(Path(".github/workflows").glob("*.yml"))
    errors = []
    for path in paths:
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    if errors:
        for error in errors:
            print(f"gate: ERROR: {error}", file=sys.stderr)
        return 1
    print(f"check_action_pins: {len(paths)} workflow file(s) ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
