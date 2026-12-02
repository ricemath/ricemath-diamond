"""Generate Weyl oracle rows with independent Choi singular-value checks."""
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


def choi(d: int, p: list[Any]) -> Any:
    """Definition O: input-first matrix entries at 60 digits."""
    return mp.matrix([
        [sum(mp.mpf(p[x*d+z]) * mp.exp(2j*mp.pi*z*(i-j)/d) for z in range(d))
         if (b-j) % d == x else mp.mpc(0)
         for j in range(d) for b in range(d)]
        for i in range(d) for a in range(d) for x in [(a-i) % d]])


def cross(d: int, p: list[float]) -> np.ndarray:
    """Route X: Kraus vectors from Kronecker products, then SVD."""
    identity = np.eye(d)
    shift = np.roll(identity, 1, axis=0)
    clock = np.diag(np.exp(2j*np.pi*np.arange(d)/d))
    omega = identity.reshape(-1)
    j = np.zeros((d*d, d*d), complex)
    for x in range(d):
        for z in range(d):
            w = np.linalg.matrix_power(shift, x) @ np.linalg.matrix_power(clock, z)
            v = np.kron(identity, w) @ omega
            j += p[x*d+z] * np.outer(v, v.conj())
    return j


def inputs() -> list[tuple[str, int, list[float], str]]:
    """Seeded, dyadic, dimension-limit and named-error cases."""
    rng = np.random.default_rng(20261201)
    cases = []
    for d in [1, 2, 3, 4, 16, 2, 3, 4]:
        p, q = [G["reals"](rng.dirichlet(np.ones(d*d))) for _ in range(2)]
        if len(cases) == 0 or d == 2:
            p, q = [1.0] + [0.0]*(d*d-1), [1/(d*d)]*(d*d)
        cases.append((D, d, p+q, "-"))
        cases.append((H, d, [0.125, 0.875] if d != 1 else [-2.0, 3.0], "-"))
        if d <= 4:
            cases.append((C, d, p, "-"))
    cases.append((C, 4, [1/16]*16, "-"))
    cases += [(D, 0, [], "d"), (D, 2, [], "p"), (D, 1, [1, math.nan], "q"),
              (D, 1, [-0.25, 1], "p"), (H, 0, [math.nan]*2, "d"),
              (H, 17, [0, 1], "d"), (H, 2, [math.nan, 0], "p"),
              (H, 2, [0, math.inf], "q"), (C, 5, [], "d"),
              (C, 2, [], "p"), (C, 1, [math.inf], "p"), (C, 1, [1], "out")]
    return cases


def rows(t: type[np.float32] | type[np.float64]) -> list[str]:
    """Round inputs to f32; measure the float method for C9 bounds."""
    cases = inputs()
    out = []
    for f, d, a, error in cases:
        o, x, scale, k = [], [], 1, 32
        if error == "-":
            if f == H:
                delta = mp.mpf(a[0])-mp.mpf(a[1])
                weights = [delta*(1-mp.mpf(1)/d)] + [-delta/d]*(d-1) + [0]*(d*d-d)
                o = [sum(abs(v) for v in weights)]
                g, fd = abs(t(a[0])-t(a[1])), t(d)
                mirror = [t(t(g+g)*t(t(fd-t(1))/fd))]
            elif f == D:
                weights = [mp.mpf(v)-mp.mpf(w) for v, w in zip(a[:d*d], a[d*d:], strict=True)]
                o = [sum(abs(v) for v in weights)]
                mirror = [t(0)]
                for v, w in zip(a[:d*d], a[d*d:], strict=True):
                    mirror[0] = t(mirror[0]+abs(t(t(v)-t(w))))
            else:
                weights = list(map(mp.mpf, a))
                j = choi(d, weights)
                o = [v for value in j for v in (value.real, value.imag)]
                mirror = [t(0)]*(2*d**4)
                for i in range(d):
                    for b in range(d):
                        for h in range(d):
                            c = (b+h-i) % d
                            s = np.complex64(0) if t == np.float32 else np.complex128(0)
                            for z in range(d):
                                angle = t(t(t(t(2*math.pi)*t(z))*t(t(i)-t(h)))/t(d))
                                phase = complex(t(np.cos(angle)), t(np.sin(angle)))
                                s += phase * t(a[((b-i) % d)*d+z])
                            at = 2*((i*d+b)*d*d+h*d+c)
                            mirror[at:at+2] = [t(s.real), t(s.imag)]
            jx = cross(d, list(map(float, weights)))
            x = ([v for value in jx.flat for v in (value.real, value.imag)] if f == C
                 else [sum(np.linalg.svd(jx, compute_uv=False))/d])
            if f != C:
                # The Choi matrix splits into d orthogonal shift blocks, each d by d.
                trace = sum(sum(abs(v) for v in mp.eighe(mp.matrix([
                    [sum(weights[b*d+z]*mp.exp(2j*mp.pi*z*(i-h)/d) for z in range(d))
                     for h in range(d)] for i in range(d)]), eigvals_only=True))
                            for b in range(d))/d
                assert abs(trace-o[0]) < mp.mpf("1e-50")
            scale = max(1, *(abs(float(v)) for v in o), math.hypot(*a))
            eps = float(np.finfo(t).eps)
            err = max(float(abs(mp.mpf(float(v))-w)) for v, w in zip(mirror, o, strict=True))
            k = G["pow2_at_least"](8*err/(eps*scale))
            assert max(abs(float(v)-float(w)) for v, w in zip(x, o, strict=True)) <= 1e-6*scale
        out.append("\t".join([f, "short" if error == "out" else "default",
                             "error" if error != "-" else "channel", str(d), fmt(a),
                             "-" if error == "-" else f"InvalidInput:{error}",
                             fmt(o), G["fmt"](scale), str(k), fmt(x)]))
    return out


def fmt(values: list[Any]) -> str:
    """Serialize scalar or flattened complex entries."""
    return ";".join(G["fmt"](float(v)) for v in values) or "-"


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--date", required=True)
date = parser.parse_args().date
for t, suffix in [(np.float64, ""), (np.float32, "_f32")]:
    header = (f"# gen_weyl.py 1.0; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits\n"
              "# bound: k eps scale; scale=max(1,max abs(O),norm(args)); "
              "k least power of two >=8 mirror error/(eps scale), minimum 32; X bound 1e-6 scale\n")
    path = HERE.parent.parent / "tests" / "data" / f"weyl{suffix}.tsv"
    path.write_text(header + "\t".join(G["COLUMNS"]) + "\n" + "\n".join(rows(t)) + "\n",
                    encoding="utf-8")
