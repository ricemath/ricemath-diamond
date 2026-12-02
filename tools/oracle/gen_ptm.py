"""Fixtures of the Pauli transfer matrix, the process fidelity and the unitarity.

Reads tools/oracle/ (formulas.py, gen_fixtures.py) and changes nothing there. Writes
tests/data/ptm.tsv (f64 rows) and tests/data/ptm_f32.tsv (the same inputs, f32 tolerance).
Route O: mpmath at 60 digits by index sums from the Choi matrix J. Route X: numpy in float64
from the Kraus form. The float mirror (numpy, the stated method in complex64 and complex128)
sets the tolerance factor k of each row.

Run: nice -n 10 <oracle python> -I tools/oracle/gen_ptm.py --date YYYY-MM-DD
"""

import argparse
import importlib.util
import math
import pathlib
import platform
import types

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data"
VERSION = "1.0"
K_FLOOR = 32
X_TOL = 1e-6
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]


def load(name: str) -> types.ModuleType:
    """Load a module of tools/oracle/ by path (read only)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


G = load("gen_fixtures")
F = G.F
mp.mp.dps = 60
ROWS: list[dict] = []


def add(key: str, ints: list[int], args: list[float], error: str = "-",
        kraus: list[np.ndarray] | None = None) -> None:
    """Add a row (key: "function case"; kraus: the Kraus operators for route X, or None)."""
    function, case = key.split()
    ROWS.append({"function": function, "case": case, "ints": ints, "args": args,
                 "error": error, "kraus": kraus})


def depolarizing(n: int, p: float) -> list[np.ndarray]:
    """Kraus operators of (1 - p) rho + p I / d."""
    d2 = 4**n
    probs = [p / d2] * d2
    probs[0] += 1 - p
    return G.pauli_channel(probs)


def channels(n: int) -> list[tuple[str, list[np.ndarray]]]:
    """Return the named channels of n qubits."""
    d = 2**n
    out = [
        ("identity", [np.eye(d, dtype=complex)]),
        ("unitary", [G.unitary(d)]),
        ("depolarizing", depolarizing(n, 0.5)),
        ("random", G.kraus_random(d, d, 3)),
    ]
    if n == 1:
        out.append(("damping", G.amp_damp(0.25)))
        out.append(("pauli", G.pauli_channel([0.5, 0.25, 0.125, 0.125])))
    else:
        out.append(("pauli", G.pauli_channel([1 / 16] * 16)))
        out.append(("pauli", G.pauli_channel([0.5] + [0.5 / 15] * 15)))
    return out


def build_rows() -> None:
    """All rows."""
    for fn in ("pauli_transfer_matrix", "unitarity"):
        for n in (1, 2):
            for case, ks in channels(n):
                add(f"{fn} {case}", [n], G.hargs(G.choi(ks)), kraus=ks)
        add(f"{fn} error", [0], [], "InvalidInput:n")
        add(f"{fn} error", [3], [], "InvalidInput:n")
        add(f"{fn} error", [1], G.nonherm(4), "InvalidInput:j")
        add(f"{fn} error", [1], G.hargs(np.eye(2)), "InvalidInput:j")
        add(f"{fn} error", [1], G.nan_at(G.hargs(G.choi([np.eye(2)])), 3), "InvalidInput:j")
    fn = "process_fidelity"
    for d in (1, 2, 3, 4):
        ks = G.kraus_random(d, d, 2)
        add(f"{fn} random", [d], G.hargs(G.choi(ks)), kraus=ks)
    add(f"{fn} identity", [2], G.hargs(G.choi([np.eye(2)])), kraus=[np.eye(2, dtype=complex)])
    ks = depolarizing(1, 0.5)
    add(f"{fn} depolarizing", [2], G.hargs(G.choi(ks)), kraus=ks)
    ks = [G.unitary(3)]
    add(f"{fn} unitary", [3], G.hargs(G.choi(ks)), kraus=ks)
    ks = [G.unitary(4)]
    add(f"{fn} unitary", [4], G.hargs(G.choi(ks)), kraus=ks)
    add(f"{fn} error", [0], [], "InvalidInput:d")
    add(f"{fn} error", [5], [], "InvalidInput:d")
    add(f"{fn} error", [2], G.hargs(np.eye(2)), "InvalidInput:j")
    add(f"{fn} error", [2], G.nonherm(4), "InvalidInput:j")


# ---- route O -----------------------------------------------------------------------------------


def sparse_pauli(word: str) -> list[tuple[int, int, mp.mpc]]:
    """Return the nonzero entries (row, col, value) of a Pauli string in mpmath."""
    m = F.pauli_word(word)
    return [(r, c, m[r, c]) for r in range(m.rows) for c in range(m.cols) if m[r, c] != 0]


def ptm_o(n: int, args: list[float]) -> list[mp.mpf]:
    """R[p 4^n + q] = re sum_ijab P_q[i][j] P_p[b][a] J[(i d + a), (j d + b)] / d."""
    d = 2**n
    jm = F.mat(args, d * d)
    sp = [sparse_pauli(w) for w in F.words(n)]
    out = []
    for pp in sp:
        for pq in sp:
            s = mp.mpc(0)
            for i, c, vq in pq:
                for b, a, vp in pp:
                    s += vq * vp * jm[i * d + a, c * d + b]
            out.append(s.real / d)
    return out


def fidelity_o(d: int, args: list[float]) -> mp.mpf:
    """sum_ij re J[(i d + i), (j d + j)] / d^2."""
    jm = F.mat(args, d * d)
    return mp.fsum(jm[i * d + i, k * d + k].real for i in range(d) for k in range(d)) / d**2


def unitarity_of(r: list, n: int) -> float:
    """Sum over p, q >= 1 of R_pq^2 / (d^2 - 1) for any float type of the entries."""
    dim = 4**n
    total = sum(r[p * dim + q] ** 2 for p in range(1, dim) for q in range(1, dim))
    return total / (dim - 1)


def route_o(row: dict) -> list[mp.mpf]:
    """Return the oracle values of a row."""
    n_or_d = row["ints"][0]
    if row["function"] == "process_fidelity":
        return [fidelity_o(n_or_d, row["args"])]
    r = ptm_o(n_or_d, row["args"])
    return r if row["function"] == "pauli_transfer_matrix" else [unitarity_of(r, n_or_d)]


# ---- route X (numpy from the Kraus form) and the float mirror ----------------------------------


def ptm_x(n: int, ks: list[np.ndarray]) -> np.ndarray:
    """R[p, q] = re sum_K Tr(P_p K P_q K^dagger) / d, flattened."""
    d = 2**n
    ps = [G.pauli(w) for w in F.words(n)]
    r = np.array([[sum(np.einsum("ab,bc,cd,da->", pp, k, pq, k.conj().T).real for k in ks) / d
                   for pq in ps] for pp in ps])
    return r.reshape(-1)


def route_x(row: dict) -> list[float] | None:
    """Return the numpy values of a row, or None."""
    ks = row["kraus"]
    if ks is None:
        return None
    k0 = row["ints"][0]
    if row["function"] == "process_fidelity":
        return [sum(abs(np.trace(k)) ** 2 for k in ks) / k0**2]
    r = ptm_x(k0, ks)
    if row["function"] == "pauli_transfer_matrix":
        return [float(v) for v in r]
    return [float(unitarity_of(list(r), k0))]


def mirror(row: dict, dtype: type) -> list[float]:
    """Return the stated method in complex64 or complex128, summed with einsum."""
    k0 = row["ints"][0]
    a = np.array(row["args"], dtype=np.float64)
    if row["function"] == "process_fidelity":
        j = (a[0::2] + 1j * a[1::2]).astype(dtype).reshape(k0 * k0, k0 * k0)
        s = sum(j[i * k0 + i, k * k0 + k].real for i in range(k0) for k in range(k0))
        return [float(s / k0**2)]
    d = 2**k0
    j4 = (a[0::2] + 1j * a[1::2]).astype(dtype).reshape(d, d, d, d)
    ps = [G.pauli(w).astype(dtype) for w in F.words(k0)]
    rt = np.float32 if dtype is np.complex64 else np.float64
    r = [rt(np.einsum("ic,ba,iacb->", pq, pp, j4).real / rt(d)) for pp in ps for pq in ps]
    if row["function"] == "pauli_transfer_matrix":
        return [float(v) for v in r]
    return [float(unitarity_of(r, k0))]


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two that is >= v."""
    return 2 ** math.ceil(math.log2(max(v, 1.0)))


def finish_rows() -> dict[str, float]:
    """Run the routes on every row; return the worst mirror errors per type."""
    worst = {"f32": 0.0, "f64": 0.0}
    for row in ROWS:
        if row["error"] != "-":
            continue
        o = route_o(row)
        of = [float(v) for v in o]
        norm = math.sqrt(sum(v * v for v in row["args"]))
        row["o"] = of
        row["scale"] = max(1.0, *(abs(v) for v in of), norm)
        x = route_x(row)
        if x is not None and max(abs(u - v) for u, v in zip(x, of, strict=True)) > (
                X_TOL * row["scale"]):
            x = None
        row["x"] = x
        for ty, dt in (("f32", np.complex64), ("f64", np.complex128)):
            m = mirror(row, dt)
            eps = 2.0**-23 if ty == "f32" else 2.0**-52
            err = max(abs(u - v) for u, v in zip(m, of, strict=True)) / (eps * row["scale"])
            worst[ty] = max(worst[ty], err)
            row["k_" + ty] = max(K_FLOOR, pow2_at_least(8 * err))
    return worst


def line(row: dict, ty: str) -> str:
    """One data line."""
    ints = ";".join(str(i) for i in row["ints"]) or "-"
    args = ";".join(G.fmt(v) for v in row["args"]) or "-"
    head = [row["function"], "-", row["case"], ints, args, row["error"]]
    if row["error"] != "-":
        return "\t".join([*head, *(["-"] * 4)])
    x = ";".join(G.fmt(v) for v in row["x"]) if row["x"] is not None else "-"
    return "\t".join([*head, ";".join(G.fmt(v) for v in row["o"]), G.fmt(row["scale"]),
                             str(row["k_" + ty]), x])


def main() -> int:
    """Write the two fixture files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    build_rows()
    worst = finish_rows()
    OUT.mkdir(parents=True, exist_ok=True)
    for ty, name in (("f64", "ptm.tsv"), ("f32", "ptm_f32.tsv")):
        eps = "2^-23" if ty == "f32" else "2^-52"
        head = [
            (f"# generator: tools/oracle/gen_ptm.py {VERSION}; python {platform.python_version()};"
             f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
            (f"# file: {ty} values of pauli_transfer_matrix, process_fidelity, unitarity;"
             f" {len(ROWS)} rows; eps = {eps}"),
            ("# inputs: every argument is an f32 value (both files hold the same inputs); route"
             " O: mpmath at 60 digits from the Choi matrix by index sums; route X: numpy float64"
             " from the Kraus form ('-' when farther than 1e-06 * scale from o)"),
            ("# columns: as tests/fixtures/values.tsv; o of pauli_transfer_matrix: R row-major"
             " (p outer, q inner), 4^n x 4^n values"),
            ("# route O check: max |y_i - o_i| <= k * eps * scale; scale: max(1, max |o_i|, the"
             " 2-norm of the float arguments)"),
            ("# k: the smallest power of two >= 8 * (largest error of the float mirror, units of"
             " eps * scale) per row, at least 32"),
            f"# bound: largest mirror error {worst[ty]:.2f} (units of eps * scale)",
        ]
        text = [*head, "\t".join(COLUMNS), *(line(r, ty) for r in ROWS)]
        (OUT / name).write_text("\n".join(text) + "\n", encoding="utf-8")
    print(f"wrote {len(ROWS)} rows per file; worst mirror error {worst}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
