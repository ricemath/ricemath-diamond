"""Generate parallel-copy oracle rows; run with the oracle Python and --date YYYY-MM-DD."""
import argparse
import itertools
import math
import pathlib
import platform
import runpy
from collections.abc import Callable
from typing import Any, TypeVar

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
G = runpy.run_path(str(HERE / "gen_fixtures.py"))
mp = G["mp"]
M = G["M"]
D = "unitary_diamond_copies_from_phases"
S = "unitary_discrimination_copies_from_phases"
C = "copies_for_perfect_discrimination"
Scalar = TypeVar("Scalar", bound=np.float32 | np.float64)


def arc(p: list[Any], t: Callable[[Any], Scalar]) -> Scalar:
    """Shortest arc in mpmath or in a specified numpy float type."""
    tau = t(2 * mp.pi)
    x = sorted(t(t(v) - t(tau * t(np.floor(t(t(v) / tau))))) for v in p)
    x = [t(0) if v >= tau or v < 0 else v for v in x]
    gaps = [t(t(x[0] + tau) - x[-1]), *(t(b - a) for a, b in itertools.pairwise(x))]
    at = max(range(len(gaps)), key=gaps.__getitem__)
    return t(x[-1] - x[0]) if at == 0 else t(t(x[at - 1] + tau) - x[at])


def rows(t: type[np.float32] | type[np.float64]) -> list[str]:
    """Calculate O at 60 digits, X from tensor phase sums, and C9 mirror bounds."""
    cases = [("tiny", [0, 2**-20]), ("spread", [0, 2.1, 4.2]),
             ("wrap", [-0.125, 0.125]), ("large", [1000, 1000.25])]
    inputs = [(D, name, n, p) for name, p in cases for n in (1, 2, 3, 7, 1000)]
    inputs += [(S, name, n, [w, *p]) for (name, p), n, w in
               zip(cases[:3], [1, 2, 3], [0.5, 0.125, 0.125], strict=True)]
    inputs += [(C, name, 1, p) for name, p in cases if name != "wrap"]
    errors = [(D, [], 0, "phases"), (D, [math.nan], 1, "phases"),
              (D, [0], 0, "copies"),
              (S, [math.nan], 0, "prior"), (S, [0.5], 0, "phases"),
              (S, [0.5, 0], 0, "copies"), (C, [0], 1, "NoValue"),
              (C, [0, 2**-40], 1, "NoValue")]
    output = []
    for f, name, n, raw in inputs:
        a = [G["r32"](v) for v in raw]
        p = a[1:] if f == S else a
        exact = arc([mp.mpf(v) for v in p], mp.mpf)
        if abs(n * exact - mp.pi) < mp.mpf("1e-4"):
            continue
        s = mp.mpf(1) if n * exact >= mp.pi else mp.sin(n * exact / 2)
        o = 2 * s if f == D else G["F"].discrim(mp.mpf(a[0]), s) if f == S else 0
        b = t(t(n) * arc(p, t))
        sm = t(1) if b >= t(math.pi) else t(np.sin(t(b * t(0.5))))
        ty = M.Ty("f32" if t == np.float32 else "f64")
        mirror = float(t(t(2) * sm)) if f == D else M.discrim(ty, a[0], sm) if f == S else 0
        if f == C:
            gap, pi = arc(p, t), t(math.pi)
            copies = max(1, int(mp.ceil(mp.pi / exact)))
            while t(t(copies) * gap) < pi:
                copies += 1
            while copies > 1 and t(t(copies - 1) * gap) >= pi:
                copies -= 1
            o = mirror = copies
        scale = max(1, abs(float(o)), n * math.sqrt(sum(v * v for v in p)))
        eps = float(np.finfo("float32" if t == np.float32 else "float64").eps)
        error = float(abs(mp.mpf(mirror) - o)) / (eps * scale)
        k = G["pow2_at_least"](8 * error)
        x = "-"
        if f != C and n <= 7:
            sums = [sum(v) for v in itertools.product(p, repeat=n)]
            angles = np.sort(np.remainder(sums, 2 * np.pi))
            gaps = np.diff(np.append(angles, angles[0] + 2 * np.pi))
            sx = float(np.sin(min(2 * np.pi - float(max(gaps)), math.pi) / 2))
            x = G["fmt"](2 * sx if f == D else M.discrim(M.Ty("f64"), a[0], sx))
            if abs(float(x) - float(o)) > 1e-6 * scale:
                x = "-"
        if f == C and mirror <= 16:
            x = str(max(1, math.ceil(math.pi / float(arc(p, np.float64)))))
        output.append("\t".join([f, "default", name, str(n), ";".join(map(G["fmt"], a)),
                                 "-", G["fmt"](float(o)), G["fmt"](scale), str(k), x]))
    for f, a, n, e in errors:
        error = e if e == "NoValue" else f"InvalidInput:{e}"
        output.append("\t".join([f, "default", "error", str(n),
                                 ";".join(map(G["fmt"], a)) or "-", error, "-", "1", "32", "-"]))
    return output


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--date", required=True)
date = parser.parse_args().date
for t, suffix in ((np.float64, ""), (np.float32, "_f32")):
    header = [(f"# gen_copies.py 1.0; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits; "
              "# bound: k eps scale; scale=max(1,abs(o),N*norm(phases)); copies exact in T; "
              "k: least power of two >= 8*mirror error/(eps*scale), at least 32; "
              "X bound 1e-6 scale; '-' means no X"),
              "\t".join(G["COLUMNS"])]
    path = HERE.parent.parent / "tests" / "data" / f"copies{suffix}.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(header + rows(t)) + "\n", encoding="utf-8")
