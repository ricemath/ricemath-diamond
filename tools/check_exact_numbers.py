# Exact fractions use integer division; only integer/dyadic decimals pass unmarked.
# cited: source or cited-begin: source / cited-end marks measurements.
# exact-ok: reason marks limits; exact-ok-begin: formula or generator / exact-ok-end marks tables.
"""Check scoped Rust decimal literals without rounding their values to binary floats."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r"(?P<line>//[^\n]*)|(?P<block>/\*)|"
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")|'
    r'(?P<string>(?:b|c)?")|'
    r"(?P<char>b?'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|.)|[^'\\\n])')|"
    r"(?P<identifier>[^\W\d]\w*)|(?P<other>.)",
    re.DOTALL,
)
NUMBER = re.compile(
    r"(?P<number>0[xob][\da-fA-F_]+|"
    r"[0-9][0-9_]*(?:\.(?!\.)(?:[0-9][0-9_]*|(?=[^\w]|$)))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?"
    r"(?:f(?:32|64)|[ui](?:8|16|32|64|128|size))?)|"
    r"(?P<identifier>[^\W\d]\w*)|(?P<range>\.\.(?:=)?)|(?P<dot>\.)|(?P<other>\S)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")
TEST_LINE = re.compile(r"(?m)^[ \t]*#\[cfg\(test\)\][ \t]*$")


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    for token in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if token[0] == "/*" else -1
        if depth == 0:
            return start + token.end()
    return len(text)


def literal_end(text: str, token: re.Match[str]) -> int:
    """Find the end of a raw string, quoted string or block comment."""
    if token.lastgroup == "block":
        return block_end(text, token.end())
    if token.group("raw") is not None:
        closing = '"' + token["hashes"]
        end = text.find(closing, token.end())
        return len(text) if end < 0 else end + len(closing)
    if token.lastgroup == "string":
        closing_quote = re.search(r'\\.|"', text[token.end() :], re.DOTALL)
        position = token.end()
        while closing_quote is not None:
            position += closing_quote.end()
            if closing_quote[0] == '"':
                return position
            closing_quote = re.search(r'\\.|"', text[position:], re.DOTALL)
        return len(text)
    return token.end()


def code_and_comments(text: str) -> tuple[str, list[tuple[int, str]]]:
    """Blank non-code while retaining newlines and actual line comments."""
    pieces: list[str] = []
    comments: list[tuple[int, str]] = []
    position = 0
    while position < len(text):
        token = LEXEME.match(text, position)
        assert token is not None
        end = literal_end(text, token)
        hidden = token.lastgroup not in {"identifier", "other"}
        if token.lastgroup == "line":
            comments.append((position, token[0][2:].strip()))
        piece = text[position:end]
        pieces.append(re.sub(r"[^\n]", " ", piece) if hidden else piece)
        position = end
    return "".join(pieces), comments


def marked_lines(
    text: str,
    comments: list[tuple[int, str]],
    filename: str,
) -> tuple[set[int], list[str]]:
    """Validate mark text and collect lines covered by inline or block marks."""
    allowed: set[int] = set()
    errors: list[str] = []
    active: set[str] = set()
    by_line = {text.count("\n", 0, offset) + 1: comment for offset, comment in comments}
    for line in range(1, text.count("\n") + 2):
        mark = MARK.fullmatch(by_line.get(line, ""))
        if mark is not None:
            name, kind, reason = mark.groups()
            if kind == "-end" and reason is None:
                active.discard(name)
            elif reason is None or not reason.strip():
                errors.append(f"{filename}:{line}: mark {name}{kind or ''} needs text after colon")
            elif kind == "-end":
                errors.append(f"{filename}:{line}: end mark {name}-end must not have a colon")
            elif kind == "-begin":
                active.add(name)
            else:
                allowed.add(line)
        if active:
            allowed.add(line)
    return allowed, errors


def is_exact(literal: str) -> bool:
    """Test the exact rational value for an integer or a dyadic fraction."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def decimal_tokens(code: str) -> list[tuple[int, str]]:
    """Find decimal tokens, excluding integer suffixes, bases and tuple indexes."""
    found: list[tuple[int, str]] = []
    previous = ""
    for token in NUMBER.finditer(code):
        literal = token[0]
        if token.lastgroup == "number" and previous != ".":
            decimal = re.search(
                r"[.eE]|f(?:32|64)$", re.sub(r"[ui](?:8|16|32|64|128|size)$", "", literal)
            )
            if not literal.startswith(("0x", "0o", "0b")) and decimal:
                found.append((code.count("\n", 0, token.start()) + 1, literal))
        previous = literal
    return found


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for Rust code before its test module."""
    code, comments = code_and_comments(text)
    cutoff = TEST_LINE.search(code)
    end = cutoff.start() if cutoff else len(code)
    allowed, errors = marked_lines(
        text[:end],
        [(offset, comment) for offset, comment in comments if offset < end],
        filename,
    )
    errors.extend(
        f"{filename}:{line}: literal {literal} is not exact; use a fraction or mark"
        for line, literal in decimal_tokens(code[:end])
        if line not in allowed and not is_exact(literal)
    )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List the required accepted forms and lexical boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"',
        "// 0.1",
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\x30'; '\\u{0030}'; b'0'; '\\''; '\\\\'",
        'b"0.1"; c"0.2"; br##"0.3"##; cr"0.4"',
        '"escaped \\" 0.1"; r###"0.2"# 0.3"###',
        "0xff_u64; 0xDEAD; 1usize; 2i128; 0..=3; 1e+3; 2.; 0e-50",
        '"#[cfg(test)]"; /* #[cfg(test)] */ 0.5',
    )


def failing_cases() -> tuple[str, ...]:
    """List rejected decimals, empty marks and misleading comment text."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited-end:",
        "// exact-ok-end:",
        "// cited-end: unexpected",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        '"// cited: fake"; 0.1',
        "/* // cited: fake */ 0.1",
        "fn f<'a>() { 0.1; }",
        'r#"0.2"#; 0.1',
        "pair.0 + 0.1",
        "1..0.1",
        "1..=0.1",
        '"#[cfg(test)]";\n0.1',
        "/* #[cfg(test)] */\n0.1",
        "// cited: \n0.1",
        "// exact-ok-begin: \n0.1",
    )


def self_test() -> None:
    """Exercise every required passing and failing form entirely in memory."""
    for text in passing_cases():
        assert not check_text(text, "memory.rs"), text
    for text in failing_cases():
        assert check_text(text, "memory.rs"), text
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "memory.rs") == [expected]
    assert not check_text("fn f() {\n1.0 / 3.0;\n}", "memory.rs")
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Check each scope path relative to the repository root, failing if missing."""
    errors: list[str] = []
    for name in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run either the in-memory regression suite or the checked-in scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope()
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
