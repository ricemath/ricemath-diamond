from pathlib import Path


def cut(path, start, end, new=""):
    p = Path(path)
    text = p.read_text()
    a = text.index(start)
    b = text.index(end) if end else len(text)
    p.write_text(text[:a] + new + text[b:])


I, N, T = "docs/python-install.md", "docs/python-notes.md", "python/tests/test_pypi_docs.py"
cut(I, "The same check as a Python program:", "## Build from source")
cut(I, "In PowerShell, use this command:", "## Use a self-built C library",
    "In PowerShell, run `cd python`, then `maturin build --release --locked -o ../target/wheels`.\n\n")
cut(N, "No argument has a default value.", "## Threads and the GIL", "No argument has a default value.\n\n")
cut(N, "The dictionary `FUNCTIONS`", None, "The dictionary `FUNCTIONS` maps each function name to its function.\n")
cut(T, "\n\ndef test_documents_have_python_blocks", None)
cut(T, "@pytest.mark.parametrize(\n    \"code\",", "def test_python_block_runs",
    '@pytest.mark.parametrize("code", blocks(NAMES[0]) + blocks(NAMES[2]))\n')
