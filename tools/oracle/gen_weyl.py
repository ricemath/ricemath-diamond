"""Generate independent Weyl oracle values and C9 float-mirror bounds."""
import argparse
import math
import pathlib
import platform
import runpy
from typing import Any

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
G = runpy.run_path(str(HERE / "gen_fixtures.py"))
mp = G["mp"]
D, H, C = "weyl_channel_diamond", "dephasing_diamond", "weyl_channel_choi"


def choi(d: int, p: list[Any]) -> mp.matrix:
    """Route O, from input-first entries; each shift gives an orthogonal block."""
    return mp.matrix([[sum(p[x*d+z]*mp.exp(2j*mp.pi*z*(i-j)/d) for z in range(d))
                       if (b-j) % d == x else mp.mpc(0)
                       for j in range(d) for b in range(d)]
                      for i in range(d) for a in range(d) for x in [(a-i) % d]])


def cross(d: int, p: list[float]) -> np.ndarray:
    """Route X, from Kronecker Kraus vectors."""
    eye = np.eye(d)
    shift, clock = np.roll(eye, 1, axis=0), np.diag(np.exp(2j*np.pi*np.arange(d)/d))
    j = np.zeros((d*d, d*d), complex)
    for x in range(d):
        for z in range(d):
            w = np.linalg.matrix_power(shift, x) @ np.linalg.matrix_power(clock, z)
            v = np.kron(eye, w) @ eye.reshape(-1)
            j += p[x*d+z]*np.outer(v, v.conj())
    return j


def inputs() -> list[tuple[str, int, list[float], str]]:
    """Seeded, dyadic, dimension-limit and named-error cases, all f32 inputs."""
    rng, cases = np.random.default_rng(20261201), []
    for d in [1, 2, 3, 4, 16, 2, 3, 4]:
        p, q = [G["reals"](rng.dirichlet(np.ones(d*d))) for _ in range(2)]
        if d in (1, 2):
            p, q = [1.0]+[0.0]*(d*d-1), [1/(d*d)]*(d*d)
        cases.extend([(D, d, p+q, "-"), (H, d, [0.125, 0.875], "-")])
        if d <= 4:
            cases.append((C, d, p, "-"))
    return [*cases, (C, 4, [1/16]*16, "-"), (D, 0, [], "d"), (D, 2, [], "p"),
                    (D, 1, [1, math.nan], "q"), (D, 1, [-0.25, 1], "p"),
                    (H, 0, [math.nan]*2, "d"), (H, 17, [0, 1], "d"),
                    (H, 2, [math.nan, 0], "p"), (H, 2, [0, math.inf], "q"),
                    (C, 5, [], "d"), (C, 2, [], "p"), (C, 1, [math.inf], "p"),
                    (C, 1, [1], "out")]


def values(f: str, d: int, a: list[float], t: type[np.float32] | type[np.float64]
           ) -> tuple[list[Any], list[float], list[float]]:
    """Definition, float mirror, and independent X values (no Rust calls)."""
    if f == H:
        delta = mp.mpf(a[0])-mp.mpf(a[1])
        p = [delta*(1-mp.mpf(1)/d)]+[-delta/d]*(d-1)+[0]*(d*d-d)
        g, fd = abs(t(a[0])-t(a[1])), t(d)
        mirror = [float(t(t(g+g)*t(t(fd-t(1))/fd)))]
    elif f == D:
        p = [mp.mpf(v)-mp.mpf(w) for v, w in zip(a[:d*d], a[d*d:], strict=True)]
        mirror = [float(np.cumsum(abs(np.array(a[:d*d], t)-np.array(a[d*d:], t)), dtype=t)[-1])]
    else:
        p = list(map(mp.mpf, a))
        r, c = np.indices((d*d, d*d))
        i, j, x = r//d, c//d, (r % d-r//d) % d
        re, im = np.zeros_like(r, dtype=t), np.zeros_like(r, dtype=t)
        for z in range(d):
            angle = t(2*math.pi)*t(z)*(i.astype(t)-j.astype(t))/t(d)
            weight = np.array(a, t)[x*d+z]
            re, im = re+np.cos(angle)*weight, im+np.sin(angle)*weight
        mask = (c % d-j) % d == x
        mirror = np.stack((re*mask, im*mask), axis=-1).ravel().tolist()
    jx = cross(d, list(map(float, p)))
    if f == C:
        return ([v for z in choi(d, p) for v in (z.real, z.imag)], mirror,
                np.stack((jx.real, jx.imag), axis=-1).ravel().tolist())
    o = sum(abs(v) for v in p)
    blocks = [mp.matrix([[sum(p[b*d+z]*mp.exp(2j*mp.pi*z*(i-j)/d) for z in range(d))
                          for j in range(d)] for i in range(d)]) for b in range(d)]
    trace = sum(sum(abs(v) for v in mp.eighe(b, eigvals_only=True)) for b in blocks)/d
    assert abs(trace-o) < mp.mpf("1e-50")
    return [o], mirror, [float(sum(np.linalg.svd(jx, compute_uv=False))/d)]


def fmt(values: list[Any]) -> str:
    """Serialize scalar or flattened complex entries."""
    return ";".join(G["fmt"](float(v)) for v in values) or "-"


def rows(t: type[np.float32] | type[np.float64]) -> list[str]:
    """Measure k: least power of two >=8 mirror error/(eps scale), minimum 32."""
    out = []
    for f, d, a, error in inputs():
        o, x, scale, k = [], [], 1, 32
        if error == "-":
            o, mirror, x = values(f, d, a, t)
            scale = max(1, *(abs(float(v)) for v in o), math.hypot(*a))
            err = max(float(abs(mp.mpf(v)-w)) for v, w in zip(mirror, o, strict=True))
            k = G["pow2_at_least"](8*err/(float(np.finfo(t).eps)*scale))
            assert max(abs(v-float(w)) for v, w in zip(x, o, strict=True)) <= 1e-6*scale
        out.append("\t".join([f, "short" if error == "out" else "default", "channel", str(d),
                             fmt(a), "-" if error == "-" else f"InvalidInput:{error}",
                             fmt(o), G["fmt"](scale), str(k), fmt(x)]))
    return out


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--date", required=True)
date = parser.parse_args().date
for t, suffix in [(np.float64, ""), (np.float32, "_f32")]:
    header = (f"# gen_weyl.py 1.0; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits\n"
              "# bound: k eps scale; scale=max(1,max abs(O),norm(args)); "
              "k least power of two >=8 mirror error/(eps scale), minimum 32; X bound 1e-6 scale\n")
    path = HERE.parent.parent / "tests" / "data" / f"weyl{suffix}.tsv"
    path.write_text(header+"\t".join(G["COLUMNS"])+"\n"+"\n".join(rows(t))+"\n", encoding="utf-8")
