"""Write tests/data/fidelity.tsv and tests/data/fidelity_f32.tsv.

The rows are those of schatten_norm and state_fidelity.

Run from the repository root with the oracle Python (mpmath, numpy):

    nice -n 10 <python> -I tools/oracle/gen_fidelity.py --date YYYY-MM-DD

Imports tools/oracle/formulas.py (read only). Route O: mpmath eighe at 60 digits. Route X:
numpy eigvalsh and eigh in float64.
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
DIGITS = 60
X_TOL = 1e-6
K_FACTOR = 8
K_FLOOR = 32
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
PS = (1.0, 1.5, 2.0, 3.0, 64.0)
DIMS = (1, 2, 4, 8)


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
RNG = np.random.default_rng(20261202)
ROWS: list[dict] = []


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return float(np.float32(v))


def pairs(m: np.ndarray) -> list[float]:
    """Re, im pairs of a matrix, row-major, rounded to f32."""
    return [r32(w) for z in np.asarray(m, dtype=complex).reshape(-1) for w in (z.real, z.imag)]


def hpairs(m: np.ndarray) -> list[float]:
    """Pairs of an exactly Hermitian f32 matrix from the lower triangle of m."""
    low = np.tril(np.asarray(m, dtype=complex), -1)
    low = np.vectorize(lambda z: complex(r32(z.real), r32(z.imag)))(low)
    return pairs(low + low.conj().T + np.diag([r32(x) for x in np.diagonal(m).real]))


def cnormal(*shape: int) -> np.ndarray:
    """Complex standard normal samples."""
    return RNG.normal(size=shape) + 1j * RNG.normal(size=shape)


def hermitian(d: int) -> np.ndarray:
    """Return a generic Hermitian matrix."""
    g = cnormal(d, d)
    return (g + g.conj().T) / 2


def state(d: int) -> np.ndarray:
    """Return a generic full-rank state."""
    g = cnormal(d, 2 * d)
    r = g @ g.conj().T
    return r / np.trace(r).real


def ket(d: int) -> np.ndarray:
    """Return d entries from 1, i, -1, -i (so |v|^2 = d)."""
    return np.array([1, 1j, -1, -1j])[RNG.integers(0, 4, size=d)]


def proj(d: int, weight: float = 1.0) -> np.ndarray:
    """Return weight * v v^dagger / d: exact in f32 for d a power of two."""
    v = ket(d)
    return weight * np.outer(v, v.conj()) / d


def nonherm(d: int) -> list[float]:
    """Pairs of a matrix whose upper triangle breaks Hermiticity."""
    m = hpairs(hermitian(d))
    m[2] = r32(m[2] + 0.25)
    return m


def add(function: str, case: str, d: int, args: list[float], error: str = "-") -> None:
    """Add a row."""
    ROWS.append({"function": function, "case": case, "ints": [d], "args": args, "error": error})


def cases() -> None:
    """Build all rows."""
    for d in DIMS:
        fams = {
            "generic": hermitian(d),
            "pure": proj(d),
            "singular": proj(d) - proj(d),
            "scaled": hermitian(d) * 2.0**60,
        }
        for case, m in fams.items():
            for p in PS:
                add("schatten_norm", case, d, [*hpairs(m), p])
    for p in (0.5, math.nan, math.inf):
        add("schatten_norm", "error", 2, [*hpairs(hermitian(2)), p], "InvalidInput:p")
    add("schatten_norm", "error", 0, [1.0], "InvalidInput:d")
    add("schatten_norm", "error", 3, [*nonherm(3), 2.0], "InvalidInput:a")
    for d in DIMS:
        rank2 = proj(d, 0.5) + proj(d, 0.5)
        add("state_fidelity", "generic", d, [*hpairs(state(d)), *hpairs(state(d))])
        add("state_fidelity", "pure", d, [*hpairs(proj(d)), *hpairs(state(d))])
        add("state_fidelity", "singular", d, [*hpairs(rank2), *hpairs(proj(d))])
        add("state_fidelity", "equal", d, hpairs(rank2) * 2)
    r = state(2)
    add("state_fidelity", "error", 0, [], "InvalidInput:d")
    add("state_fidelity", "error", 3, [*nonherm(3), *hpairs(state(3))], "InvalidInput:rho")
    add("state_fidelity", "error", 2, [*hpairs(r), *nonherm(2)], "InvalidInput:sigma")
    add("state_fidelity", "error", 2, [*hpairs(2 * r), *hpairs(r)], "InvalidInput:rho")
    add("state_fidelity", "error", 2, [*hpairs(r), *hpairs(2 * r)], "InvalidInput:sigma")
    neg = np.diag([1.5, -0.5]).astype(complex)
    add("state_fidelity", "error", 2, [*hpairs(neg), *hpairs(r)], "InvalidInput:rho")
    add("state_fidelity", "error", 2, [*hpairs(r), *hpairs(neg)], "InvalidInput:sigma")


# ---- routes ------------------------------------------------------------------------------------


def split(c: dict) -> tuple[int, list[float], list[float]]:
    """d, the first matrix pairs and the rest of the arguments."""
    d = c["ints"][0]
    return d, c["args"][: 2 * d * d], c["args"][2 * d * d :]


def route_o(c: dict) -> float:
    """Oracle value by mpmath eighe."""
    d, first, rest = split(c)
    a = F.herm(first, d)
    vals, _ = F.eigh(a)
    if c["function"] == "schatten_norm":
        p = mp.mpf(rest[0])
        top = max(abs(v) for v in vals)
        return mp.mpf(0) if top == 0 else mp.fsum(abs(v) ** p for v in vals) ** (1 / p)
    s = F.sqrt_psd(a)
    m = s * F.herm(rest, d) * s
    m = (m + F.adj(m)) / 2
    mu = F.psd(F.eigh(m)[0])
    return mp.fsum(mp.sqrt(v) for v in mu) ** 2


def route_x(c: dict, rt: type = np.float64) -> float:
    """Return the numpy value in the type rt (float64: route X; float32: the f32 mirror)."""
    ct = np.complex64 if rt is np.float32 else np.complex128
    d, first, rest = split(c)

    def herm(pairs_: list[float]) -> np.ndarray:
        z = np.array(pairs_[0::2], dtype=ct) + 1j * np.array(pairs_[1::2], dtype=ct)
        return np.tril(z.reshape(d, d)) + np.tril(z.reshape(d, d), -1).conj().T * (1 - np.eye(d))

    a = herm(first)
    if c["function"] == "schatten_norm":
        lam = np.abs(np.linalg.eigvalsh(a)).astype(rt)
        top = lam.max()
        p = rt(rest[0])
        return float(top * ((lam / top) ** p).sum() ** (rt(1) / p)) if top > 0 else 0.0
    w, v = np.linalg.eigh(a)
    root = (v * np.sqrt(np.maximum(w, 0)).astype(rt)) @ v.conj().T
    mu = np.linalg.eigvalsh(root @ herm(rest) @ root)
    return float(np.sqrt(np.maximum(mu, 0)).sum() ** 2)


def scale_of(c: dict, o: float) -> float:
    """max(1, |o|, 2-norm of the matrix arguments; p is not counted)."""
    d = c["ints"][0]
    a = c["args"][: 2 * d * d] if c["function"] == "schatten_norm" else c["args"]
    return max(1.0, abs(o), math.sqrt(math.fsum(v * v for v in a)))


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v, at least K_FLOOR."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


def run() -> dict:
    """Fill o, scale, x and k of every row; return the header numbers."""
    stats = {"x_dropped": 0, "worst": {"f32": {}, "f64": {}}}
    groups: dict[tuple, list[dict]] = {}
    for c in ROWS:
        if c["error"] != "-":
            continue
        o = route_o(c)
        c["o"] = float(o)
        c["scale"] = scale_of(c, c["o"])
        x = route_x(c)
        c["x"] = x if abs(x - c["o"]) <= X_TOL * c["scale"] else None
        stats["x_dropped"] += c["x"] is None
        groups.setdefault((c["function"], c["case"]), []).append(c)
    for ty, rt in (("f32", np.float32), ("f64", np.float64)):
        eps = float(np.finfo(rt).eps)
        for (fn, case), rows in groups.items():
            err = max(abs(route_x(c, rt) - c["o"]) / (eps * c["scale"]) for c in rows)
            if fn == "state_fidelity" and case != "generic":
                # An exact zero eigenvalue is found as +-eps-size noise, and sqrt(noise) enters F.
                dmax = max(c["ints"][0] for c in rows)
                err = max(err, 2 * dmax * math.sqrt(8 * dmax / eps) / K_FACTOR)
            for c in rows:
                c.setdefault("k", {})[ty] = pow2_at_least(K_FACTOR * err)
            key = f"{fn} {case}"
            stats["worst"][ty][key] = err
    return stats


def fmt(v: float) -> str:
    """Shortest round-trip text of a float."""
    return repr(float(v))


def row_text(c: dict, ty: str) -> str:
    """One data line."""
    ints = ";".join(str(i) for i in c["ints"])
    args = ";".join(fmt(v) for v in c["args"]) or "-"
    head = [c["function"], "-", c["case"], ints, args]
    if c["error"] != "-":
        return "\t".join([*head, c["error"], "-", "-", "-", "-"])
    x = fmt(c["x"]) if c["x"] is not None else "-"
    return "\t".join([*head, "-", fmt(c["o"]), fmt(c["scale"]), str(c["k"][ty]), x])


def header(ty: str, date: str, stats: dict) -> list[str]:
    """Header lines of a fixture file."""
    eps = "2^-23" if ty == "f32" else "2^-52"
    worst = ", ".join(f"{k} {v:.1f}" for k, v in sorted(stats["worst"][ty].items()))
    return [
        (f"# generator: tools/oracle/gen_fidelity.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        f"# file: {ty} rows of schatten_norm and state_fidelity; {len(ROWS)} rows; eps = {eps}",
        ("# inputs: every argument is an f32 value (both files hold the same inputs); route O:"
         f" mpmath {mp.__version__} eighe at {DIGITS} digits; an oracle value is the nearest"
         " binary64 value"),
        ("# columns: as tests/fixtures/values.tsv; args: schatten_norm: the matrix pairs, then p;"
         " state_fidelity: the pairs of rho, then of sigma"),
        "# error: '-' (a value) or InvalidInput:<name>",
        ("# bound: max |y - o| <= k * eps * scale; scale: max(1, |o|, the 2-norm of the matrix"
         " arguments, p not counted)"),
        (f"# k: the smallest power of two >= {K_FACTOR} * (error of numpy in this type, in units"
         f" of eps * scale) per function and case, at least {K_FLOOR}; for a state_fidelity"
         " case with a zero eigenvalue at least 2 d sqrt(8 d / eps) eps"
         " (the root of rounding noise)"),
        ("# x (route X): numpy eigvalsh and eigh in float64 ('-': dropped, farther than"
         f" {X_TOL} * scale from o); check max |y - x| <= k * eps * scale + |x - o|"),
        f"# x values dropped: {stats['x_dropped']}",
        f"# numpy error per function and case (units of eps * scale): {worst}",
    ]


def main() -> int:
    """Build the rows and write both files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    cases()
    stats = run()
    OUT.mkdir(parents=True, exist_ok=True)
    for ty, name in (("f64", "fidelity.tsv"), ("f32", "fidelity_f32.tsv")):
        lines = [*header(ty, date, stats), "\t".join(COLUMNS)] + [row_text(c, ty) for c in ROWS]
        (OUT / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
