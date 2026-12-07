"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Imports the oracle modules of tools/oracle/ (read only), draws 3 to 6 new f32-valued inputs per
public function (main range, range ends, both sides of a regime change), checks that no input
equals a fixture input, and writes tests/sverif/generated/fresh_points.tsv with the route O value
(mpmath, 60 digits, 17 significant digits written). Never types a reference value by hand.
Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
"""

import argparse
import importlib.util
import math
import pathlib
import sys
import types

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
SEED = 20261207


def load(name: str) -> types.ModuleType:
    """Load tools/oracle/<name>.py without changing sys.path."""
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules.setdefault(name, module)
    spec.loader.exec_module(module)
    return module


def fixture_keys() -> set:
    """Return inputs of both fixture files (function, ints, args)."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        rows = [
            r
            for r in (ROOT / "tests" / "fixtures" / name).read_text().splitlines()
            if not r.startswith("#")
        ]
        cols = rows[0].split("\t")
        for line in rows[1:]:
            r = dict(zip(cols, line.split("\t"), strict=True))
            keys.add(canon(r["function"], r["ints"], r["args"]))
    return keys


def canon(function: str, ints: str, args: str) -> tuple:
    """Key of an input after rounding every argument to f32 and to f64."""
    vals = [] if args == "-" else [float(v) for v in args.split(";")]
    return (function, ints, tuple(float(np.float32(v)) for v in vals), tuple(vals))


def _scaled(a: list[float], e: int) -> list[float]:
    return [float(v) for v in np.ldexp(np.array(a), e)]


def _matrices(fx: types.ModuleType, cases: list) -> None:
    hargs = fx.hargs
    S = fx.state
    H = fx.hermitian

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    for fn in ("hermitian_eigenvalues", "hermitian_eigen"):
        for d in (1, 5, 16):
            add(fn, "range", [d], hargs(H(d)))
        add(fn, "big", [3], _scaled(hargs(H(3)), 100))
        add(fn, "small", [3], _scaled(hargs(H(3)), -100))
    for d in (3, 5, 16):
        add("psd_sqrt", "range", [d], hargs(S(d)))
    add("psd_sqrt", "rank", [3], hargs(np.diag([0.5, 0.5, 0.0])))
    for n in (1, 2, 4):
        add("trace_norm", "range", [2**n], hargs(H(2**n)))
        add("operator_norm", "range", [2**n], hargs(H(2**n)))
    for fn in ("trace_norm", "operator_norm"):
        add(fn, "big", [3], _scaled(hargs(H(3)), 60))
        add(fn, "small", [3], _scaled(hargs(H(3)), -60))
    for w in (0.0, 0.3125, 1.0):
        add("helstrom_success", "prior", [3], [w, *hargs(S(3)), *hargs(S(3))])


def _choi_cases(fx: types.ModuleType, cases: list) -> None:
    hargs = fx.hargs
    gargs = fx.gargs
    U = fx.unitary
    S = fx.state
    K = fx.kraus_random
    C = fx.choi
    rng = fx.RNG

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    for d_in, d_out, m in ((1, 3, 1), (3, 2, 2), (5, 3, 2)):
        add(
            "choi_from_kraus",
            "range",
            [d_in, d_out],
            [v for k in K(d_in, d_out, m) for v in gargs(k)],
        )
    for d in (1, 3, 4):
        add("choi_of_unitary", "range", [d], gargs(U(d)))
    for d_in, d_out in ((1, 3), (3, 2), (4, 4)):
        add("choi_output_trace", "range", [d_in, d_out], hargs(C(K(d_in, d_out, 2))))
    for d_in, d_out in ((1, 3), (3, 2), (4, 4), (5, 2)):
        m1 = max(2, -(-d_in // d_out))
        j1, j2 = C(K(d_in, d_out, m1)), C(K(d_in, d_out, m1 + 1))
        add("diamond_bounds", "range", [d_in, d_out], hargs(j1 - j2))
        add("diamond_distance_bounds", "range", [d_in, d_out], hargs(j1) + hargs(j2))
        if d_in > 1:
            v = rng.normal(size=d_in) + 1j * rng.normal(size=d_in)
            add("diamond_lower_at", "range", [d_in, d_out], hargs(j1 - j2) + hargs(S(d_in)))
            add(
                "diamond_lower_product",
                "range",
                [d_in, d_out],
                hargs(j1 - j2) + gargs(v / np.linalg.norm(v)),
            )


def _pauli_cases(fx: types.ModuleType, cases: list) -> None:
    r32 = fx.r32
    reals = fx.reals
    P = fx.probs
    rng = fx.RNG

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    for n in (1, 3):
        add("pauli_diagonal_diamond", "range", [n], reals(rng.normal(size=4**n) / 4**n))
        add("pauli_channel_diamond", "range", [n], list(P(4**n)) + list(P(4**n)))
    add("pauli_diagonal_diamond", "end", [4], reals(rng.normal(size=256) / 256))
    for _ in range(3):
        add("qubit_ptm_diamond", "range", [], reals(rng.uniform(-1, 1, 6)))
    add("qubit_ptm_diamond", "end", [], [1.0, -1.0, 1.0, r32(0.7), r32(-0.7), 1.0])
    for d in (1, 3, 16):
        add("depolarizing_diamond", "range", [d], reals(rng.random(2)))
    add("depolarizing_diamond", "end", [5], [0.0, 1.0])


def _unitary_cases(fx: types.ModuleType, cases: list) -> None:
    r32 = fx.r32
    hargs = fx.hargs
    gargs = fx.gargs
    reals = fx.reals
    U = fx.unitary
    K = fx.kraus_random
    C = fx.choi
    rng = fx.RNG

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    for k in (3, 6, 12):
        add("unitary_diamond_from_phases", "range", [], reals(rng.uniform(-math.pi, math.pi, k)))
    for e in (-17, 17):
        add("unitary_diamond_from_phases", "regime", [], [0.0, r32(math.pi + e * 2.0**-18)])
    add("unitary_diamond_from_phases", "tiny", [], reals([0.7, 0.7 + 2.0**-18]))
    add("unitary_diamond_from_phases", "large", [], reals([999.125, 1001.75]))
    for _ in range(3):
        add("unitary_diamond_qubit", "range", [], gargs(U(2)) + gargs(U(2)))
    u = U(2)
    add(
        "unitary_diamond_qubit",
        "near",
        [],
        gargs(u) + gargs(u @ np.diag([np.exp(-2e-5j), np.exp(2e-5j)])),
    )
    for w in (0.0, 0.4375, 1.0):
        add("unitary_discrimination_from_phases", "prior", [], [w, *reals(rng.uniform(0, 2, 4))])
    add("unitary_discrimination_from_phases", "regime", [], [0.5, 0.0, r32(math.pi - 2.0**-17)])
    add("unitary_discrimination_from_phases", "regime", [], [0.5, 0.0, r32(math.pi + 2.0**-17)])
    for w in (0.5, 0.1875, 1.0):
        add("unitary_discrimination_qubit", "prior", [], [w, *gargs(U(2)), *gargs(U(2))])
    for n in (1, 2):
        add("pauli_twirl", "range", [n], hargs(C(K(2**n, 2**n, 3))))
    add("pauli_twirl", "unitary", [2], hargs(C([U(4)])))
    for d in (2, 3, 4):
        add("average_gate_fidelity", "range", [d], hargs(C(K(d, d, 2))))


def _write_rows(fx: types.ModuleType, cases: list) -> list:
    F = fx.F
    keys = fixture_keys()
    rows, seen = [], set()
    for fn, case, ints, args in cases:
        istr = ";".join(map(str, ints)) or "-"
        astr = ";".join(repr(float(a)) for a in args) or "-"
        key = canon(fn, istr, astr)
        if key in keys or key in seen:
            sys.exit(f"input of {fn} {case} is in the fixtures or repeated")
        seen.add(key)
        c = fx.Case(fn, "-", case, ints, args)
        o = [mp.mpf(v) for v in F.ROUTES[fn][0]("-", ints, args)]
        if fn == "helstrom_success":  # spec/norms.yaml: "at most 1"; the oracle has no clip
            o = [min(mp.mpf(1), v) for v in o]
        ofl = [float(v) for v in o]
        scale = fx.scale_of(c, ofl)
        # Same stated-method mirror as the fixture generator; no crate call or fixture k.
        c.o, c.scale = ofl, scale
        errors = [fx.mirror_error(c, ty) for ty in ("f64", "f32")]
        factors = [fx.pow2_at_least(fx.K_FACTOR * err) for err in errors]
        x = F.XROUTES[fn]("-", ints, args)
        xok = (
            len(x) == len(ofl)
            and max(abs(a - b) for a, b in zip(x, ofl, strict=True)) <= 1e-6 * scale
        )
        rows.append(
            [
                fn,
                case,
                istr,
                astr,
                ";".join(mp.nstr(v, 17, min_fixed=-30, max_fixed=30) for v in o),
                repr(float(scale)),
                str(factors[0]),
                str(factors[1]),
                repr(errors[0]),
                repr(errors[1]),
                ";".join(repr(float(v)) for v in x) if xok else "-",
                "-",
            ]
        )
    return rows


def main() -> None:
    """Generate fresh independent oracle rows."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    opts = ap.parse_args()
    mp.mp.dps = 60
    fx = load("gen_fixtures")
    fx.RNG = np.random.default_rng(SEED)
    cases: list = []
    _matrices(fx, cases)
    _choi_cases(fx, cases)
    _pauli_cases(fx, cases)
    _unitary_cases(fx, cases)
    rows = _write_rows(fx, cases)
    up = "none"
    if opts.upstream_src:
        print("SKIPPED: no upstream adapter for", opts.upstream_src, file=sys.stderr)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    head = (
        f"# generator: tools/sverif/fresh_points.py 2026-12-06 mpmath {mp.__version__} "
        f"numpy {np.__version__} precision 60 seed {SEED} "
        f"k=pow2(max(32,8*mirror_error)) per-row upstream {up}"
    )
    cols = [
        "function", "case", "ints", "args", "o", "scale", "k64", "k32",
        "mirror_error64", "mirror_error32", "x", "upstream",
    ]
    OUT.write_text("\n".join([head, "\t".join(cols), *("\t".join(r) for r in rows)]) + "\n")
    print(f"{len(rows)} rows written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
