"""Generate Pauli-channel discrimination rows; run with the oracle Python and --date YYYY-MM-DD.

Run: nice -n 10 <oracle python> -I tools/oracle/gen_pdiscrim.py --date YYYY-MM-DD
Reads tools/oracle/gen_fixtures.py (imports only) and writes tests/data/pdiscrim*.tsv.
"""
import argparse
import math
import pathlib
import platform
import runpy
from collections.abc import Callable
from typing import Any

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
G = runpy.run_path(str(HERE / "gen_fixtures.py"))
mp = G["mp"]
P = "pauli_channel_discrimination"
D = "depolarizing_discrimination"
Q = "qubit_ptm_discrimination"
RNG = np.random.default_rng(20261202)


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return G["r32"](v)


def dist(n: int, k: int) -> list[float]:
    """A seeded probability list of 4^n f32 values."""
    v = RNG.random(4**n) + 0.01
    return [r32(x / v.sum()) for x in v][:k]


def qubit_probs(a: list[Any], one: Any, quarter: Any) -> list[Any]:
    """The four Pauli probabilities of a qubit transfer diagonal."""
    x, y, z = a
    return [(((one + x) + y) + z) * quarter, ((one + x) - y - z) * quarter,
            ((one - x) + y - z) * quarter, ((one - x) - y + z) * quarter]


def total(f: str, w: Any, args: list[Any], t: Callable[[Any], Any], one: Any) -> Any:
    """Return the success probability by the method, in the arithmetic t."""
    v = t(one - w)
    if f == D:
        d, p, q = args
        fd = t(d * d)
        c0 = t(t(w * t(t(one - p) + t(p / fd))) - t(v * t(t(one - q) + t(q / fd))))
        c1 = t(t(t(w * p) - t(v * q)) / fd)
        s = t(abs(c0) + t(t(fd - one) * abs(c1)))
    else:
        if f == P:
            m = len(args) // 2
            pa, pb = args[:m], args[m:]
        else:
            pa = qubit_probs(args[:3], one, t(0.25))
            pb = qubit_probs(args[3:], one, t(0.25))
        s = t(0)
        for x, y in zip(pa, pb, strict=True):
            s = t(s + abs(t(t(w * x) - t(v * y))))
    return min(one, t(t(one + s) * t(0.5)))


def trace_norm(n: int, c: list[float]) -> float:
    """Trace norm / d of the weighted Choi matrix by svd (n 1, 2) or the plain sum."""
    if n > 2:
        return float(sum(abs(x) for x in c))
    d = 2**n
    j = sum(x * np.outer(v, v.conj()) for x, v in
            ((x, G["pauli"](w).reshape(-1)) for x, w in zip(c, G["F"].words(n), strict=True))) / d
    return float(np.linalg.svd(j, compute_uv=False).sum())


def x_value(f: str, w: float, args: list[float]) -> str:
    """Route X: numpy float64."""
    one = np.float64(1)
    if f == P:
        m = len(args) // 2
        pa, pb, n = args[:m], args[m:], round(math.log(m, 4))
    elif f == Q:
        pa, pb, n = qubit_probs(args[:3], one, 0.25), qubit_probs(args[3:], one, 0.25), 1
    else:
        d, p, q = args
        if d not in (2, 4):
            return "-"
        fd, n = d * d, round(math.log2(d))
        pa = [1 - p + p / fd] + [p / fd] * (fd - 1)
        pb = [1 - q + q / fd] + [q / fd] * (fd - 1)
    c = [w * float(x) - (1 - w) * float(y) for x, y in zip(pa, pb, strict=True)]
    return G["fmt"](min(1.0, (1 + trace_norm(n, c)) / 2))


def oracle(f: str, w: float, args: list[float]) -> Any:
    """Route O: mpmath, 60 digits."""
    a = [mp.mpf(v) for v in args]
    one = mp.mpf(1)
    if f == D:
        a = [mp.mpf(int(args[0])), *a[1:]]
    return total(f, mp.mpf(w), a, lambda v: v, one)


def rows(t: type[np.float32] | type[np.float64]) -> list[str]:
    """Value rows and error rows of one precision."""
    eps = float(np.finfo(t).eps)
    cases = [
        (P, "equal", [1], 0.5, [0.5, 0.25, 0.125, 0.125] * 2),
        (P, "near", [2], 0.25, [x for _ in range(2) for x in [r32(1 / 16 + _ * 2**-12)] * 16]),
        (P, "dyadic", [1], 0.0, [0.5, 0.25, 0.125, 0.125, 0.25, 0.25, 0.25, 0.25]),
        (P, "seeded", [1], 1.0, dist(1, 4) + dist(1, 4)),
        (P, "seeded", [2], 0.5, dist(2, 16) + dist(2, 16)),
        (P, "seeded", [3], 0.25, dist(3, 64) + dist(3, 64)),
        (P, "seeded", [4], 0.5, dist(4, 256) + dist(4, 256)),
        (D, "dyadic", [2], 0.25, [2, 0.5, 0.25]),
        (D, "near", [4], 0.5, [4, r32(0.5), r32(0.5 + 2**-10)]),
        (Q, "dyadic", [], 0.5, [0.5, 0.25, 0.125, 0.5, 0.25, 0.0]),
    ]
    out = []
    for f, case, ints, w, args in cases:
        o = oracle(f, w, args)
        one = t(1)
        if f == D:
            targs = [t(args[0]), t(args[1]), t(args[2])]
            tv = total(f, t(w), targs, t, one)
        else:
            tv = total(f, t(w), [t(v) for v in args], t, one)
        scale = 1.0
        k = G["pow2_at_least"](8 * float(abs(mp.mpf(float(tv)) - o)) / (eps * scale))
        n = ints if f == P else ([int(args[0])] if f == D else [])
        flat = args[1:] if f == D else args
        out.append("\t".join([f, "default", case, ";".join(map(str, n)) or "-",
                              ";".join(map(G["fmt"], [w, *flat])), "-", G["fmt"](float(o)),
                              G["fmt"](scale), str(k), x_value(f, w, args)]))
    errors = [(P, "1", [math.nan, 0.5], "prior"), (D, "2", [0.5, 2.0, 0.5], "p"),
              (Q, "-", [0.5, 0.25], "a")]
    for f, n, a, e in errors:
        out.append("\t".join([f, "default", "error", n, ";".join(map(G["fmt"], a)),
                              f"InvalidInput:{e}", "-", "1", "32", "-"]))
    return out


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--date", required=True)
date = parser.parse_args().date
for ty, suffix in ((np.float64, ""), (np.float32, "_f32")):
    header = (f"# gen_pdiscrim.py 1.0; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits; "
              "# bound: k eps scale; scale=1; "
              "k: least power of two >= 8*mirror error/(eps*scale), at least 32; "
              "X bound 1e-6; '-' means no X")
    path = HERE.parent.parent / "tests" / "data" / f"pdiscrim{suffix}.tsv"
    path.write_text("\n".join([header, "\t".join(G["COLUMNS"]), *rows(ty)]) + "\n",
                    encoding="utf-8")
