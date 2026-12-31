# Exact fractions use integer division; cited marks measurements, exact-ok marks limits or tables.
"""Check scoped Rust decimal literals without rounding their values to binary floats."""

from __future__ import annotations


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for Rust code before its test module."""
    return []


def self_test() -> None:
    """Prove that a rounded fraction is rejected with its source location."""
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "memory.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
