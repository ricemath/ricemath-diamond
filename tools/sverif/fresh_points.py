"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Imports the oracle modules of tools/oracle/ (read only), draws 3 to 6 new f32-valued inputs per
public function (main range, range ends, both sides of a regime change), checks that no input
equals a fixture input, and writes tests/sverif/generated/fresh_points.tsv with the route O value
(mpmath, 60 digits, 17 significant digits written). Never types a reference value by hand.
Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH]
Use --annotate-upstream to add provenance limits to the retained rows without recomputing values.
"""

import argparse
import importlib.abc
import importlib.util
import itertools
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


def load_prefix(name: str) -> dict:
    """Run tools/oracle/<name>.py up to its command-line part (read only; writes no file)."""
    path = ORACLE / f"{name}.py"

    class PrefixLoader(importlib.abc.SourceLoader):
        """Source loader that stops before the command-line part; it keeps no bytecode cache."""

        def get_filename(self, _fullname: str) -> str:
            return str(path)

        def get_data(self, _path: str) -> bytes:
            src = path.read_bytes()
            return src[: src.index(b"\nparser = argparse")]

    spec = importlib.util.spec_from_loader(f"fresh_{name}", PrefixLoader(), origin=str(path))
    module = importlib.util.module_from_spec(spec)
    module.__file__ = str(path)  # the generators locate their siblings from __file__
    spec.loader.exec_module(module)
    return vars(module)


EXTRA = (
    "schatten_norm", "state_fidelity", "unitary_diamond_copies_from_phases",
    "unitary_discrimination_copies_from_phases", "copies_for_perfect_discrimination",
    "pauli_channel_discrimination", "depolarizing_discrimination", "qubit_ptm_discrimination",
    "pauli_transfer_matrix", "process_fidelity", "unitarity", "weyl_channel_diamond",
    "dephasing_diamond", "weyl_channel_choi",
)
TYPES = (("f64", np.float64, np.complex128), ("f32", np.float32, np.complex64))
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}


def _extra_cases(fx: types.ModuleType, cases: list) -> None:
    """Fresh inputs of the 14 B37 functions, in the argument layout of tests/sverif.rs."""
    reals, hargs = fx.reals, fx.hargs
    rng = np.random.default_rng(SEED + 37)

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    for d, p in ((2, 1.0), (3, 2.5), (5, 7.0), (4, 2.0)):
        add("schatten_norm", "range", [d], [p, *hargs(fx.hermitian(d))])
    for d in (2, 3, 5):
        add("state_fidelity", "range", [d], hargs(fx.state(d)) + hargs(fx.state(d)))
    for n, p in ((1, [0.3, 1.7, 2.9]), (2, [0.3, 1.7, 2.9]), (5, [0.1, 0.35]),
                 (3, [500.5, 500.875])):
        add("unitary_diamond_copies_from_phases", "range", [n], reals(p))
    for n, w, p in ((1, 0.5, [0.2, 1.3]), (2, 0.3125, [0.0, 0.45, 0.9]), (4, 0.875, [1.0, 1.25])):
        add("unitary_discrimination_copies_from_phases", "prior", [n], [w, *reals(p)])
    for p in ([0.0, 0.4], [0.0, 1.1], [0.2, 0.25, 0.3]):
        add("copies_for_perfect_discrimination", "range", [1], reals(p))
    for n, w in ((1, 0.375), (2, 0.75), (1, 0.5)):
        pa, pb = (reals(v / v.sum()) for v in (rng.random(4**n) + 0.01 for _ in range(2)))
        add("pauli_channel_discrimination", "seeded", [n], [w, *pa, *pb])
    for d, w in ((2, 0.4375), (3, 0.5), (4, 0.625)):
        add("depolarizing_discrimination", "seeded", [d], [w, *reals(rng.random(2))])
    _extra_channel_cases(fx, rng, cases)


def _extra_channel_cases(fx: types.ModuleType, rng: np.random.Generator, cases: list) -> None:
    """Fresh inputs of the PTM discrimination, transfer-matrix and Weyl functions."""
    reals, hargs = fx.reals, fx.hargs

    def add(fn: str, case: str, ints: list[int], args: list[float]) -> None:
        cases.append((fn, case, ints, args))

    def ptm_diag() -> list[float]:
        q = rng.random(4) + 0.05
        q = q / q.sum()
        return reals([q[0] + q[1] - q[2] - q[3], q[0] - q[1] + q[2] - q[3],
                      q[0] - q[1] - q[2] + q[3]])

    for w in (0.5, 0.25, 0.8125):
        add("qubit_ptm_discrimination", "seeded", [], [w, *ptm_diag(), *ptm_diag()])
    for fn in ("pauli_transfer_matrix", "unitarity"):
        for n in (1, 2):
            add(fn, "random", [n], hargs(fx.choi(fx.kraus_random(2**n, 2**n, 2))))
        add(fn, "unitary", [1], hargs(fx.choi([fx.unitary(2)])))
    for d in (2, 3, 4):
        add("process_fidelity", "random", [d], hargs(fx.choi(fx.kraus_random(d, d, 2))))
    for d in (2, 3, 5):
        p, q = (reals(rng.dirichlet(np.ones(d * d))) for _ in range(2))
        add("weyl_channel_diamond", "seeded", [d], p + q)
    for d in (2, 5, 9):
        add("dephasing_diamond", "seeded", [d], reals(rng.random(2)))
    for d in (2, 3):
        add("weyl_channel_choi", "seeded", [d], reals(rng.dirichlet(np.ones(d * d))))


def _extra_routes(fx: types.ModuleType, ns: dict, fn: str, ints: list[int], args: list[float]
                  ) -> tuple[list, dict, list | None, float]:
    """Route O (mpmath), the float mirrors of the generators, route X and the scale."""
    if fn in ("schatten_norm", "state_fidelity"):
        fi = ns["fidelity"]
        c = {"function": fn, "ints": ints,
             "args": [*args[1:], args[0]] if fn == "schatten_norm" else args}
        o = [fi.route_o(c)]
        mirrors = {ty: [fi.route_x(c, rt)] for ty, rt, _ in TYPES}
        return o, mirrors, [fi.route_x(c)], fi.scale_of(c, float(o[0]))
    if fn in ("pauli_transfer_matrix", "process_fidelity", "unitarity"):
        pt = ns["ptm"]
        d = ints[0] if fn == "process_fidelity" else 2 ** ints[0]
        jm = (np.array(args[0::2]) + 1j * np.array(args[1::2])).reshape(d * d, d * d)
        # Kraus form of the Choi matrix from its eigenvectors, for route X only.
        w, v = np.linalg.eigh(jm)
        ks = [math.sqrt(max(x, 0.0)) * v[:, i].reshape(d, d).T for i, x in enumerate(w)]
        row = {"function": fn, "ints": ints, "args": args, "kraus": ks}
        o = pt.route_o(row)
        mirrors = {ty: pt.mirror(row, ct) for ty, _, ct in TYPES}
        norm = math.sqrt(sum(a * a for a in args))
        return o, mirrors, pt.route_x(row), max(1.0, *(abs(float(v)) for v in o), norm)
    if fn in ("weyl_channel_diamond", "dephasing_diamond", "weyl_channel_choi"):
        wv = ns["weyl"]["values"]
        o, _, x = wv(fn, ints[0], args, np.float64)
        mirrors = {ty: wv(fn, ints[0], args, rt)[1] for ty, rt, _ in TYPES}
        return o, mirrors, x, max(1, *(abs(float(v)) for v in o), math.hypot(*args))
    if fn in ("pauli_channel_discrimination", "depolarizing_discrimination",
              "qubit_ptm_discrimination"):
        pd = ns["pdiscrim"]
        rest = [ints[0], *args[1:]] if fn == "depolarizing_discrimination" else args[1:]
        ma = [mp.mpf(v) for v in rest]
        o = [pd["total"](fn, mp.mpf(args[0]), ma, lambda v: v, mp.mpf(1))]
        mirrors = {ty: [float(pd["total"](fn, rt(args[0]), [rt(v) for v in rest], rt, rt(1)))]
                   for ty, rt, _ in TYPES}
        xs = pd["x_value"](fn, args[0], rest)
        return o, mirrors, None if xs == "-" else [float(xs)], 1.0
    return _copies_routes(ns["copies"], fx.F, fn, ints, args)


def _copies_routes(cp: dict, F: types.ModuleType, fn: str, ints: list[int], args: list[float]
                   ) -> tuple[list, dict, list | None, float]:
    """Run the method of tools/oracle/gen_copies.py on one fresh row."""
    arc, M = cp["arc"], cp["M"]
    n = ints[0]
    p = args[1:] if fn == "unitary_discrimination_copies_from_phases" else args
    exact = arc([mp.mpf(v) for v in p], mp.mpf)
    if fn == "copies_for_perfect_discrimination":
        o = max(1, int(mp.ceil(mp.pi / exact)))
        mirrors = {}
        for ty, rt, _ in TYPES:
            gap, copies = arc(p, rt), o
            while rt(rt(copies) * gap) < rt(math.pi):
                copies += 1
            while copies > 1 and rt(rt(copies - 1) * gap) >= rt(math.pi):
                copies -= 1
            mirrors[ty] = [copies]
        x = [max(1, math.ceil(math.pi / float(arc(p, np.float64))))]
        return [mp.mpf(o)], mirrors, x, max(1, o, math.sqrt(sum(v * v for v in p)))
    if abs(n * exact - mp.pi) < mp.mpf("1e-4"):
        sys.exit(f"{fn} input is at the regime change")
    s = mp.mpf(1) if n * exact >= mp.pi else mp.sin(n * exact / 2)
    diamond = fn == "unitary_diamond_copies_from_phases"
    o = 2 * s if diamond else F.discrim(mp.mpf(args[0]), s)
    mirrors = {}
    for ty, rt, _ in TYPES:
        b = rt(rt(n) * arc(p, rt))
        sm = rt(1) if b >= rt(math.pi) else rt(np.sin(rt(b * rt(0.5))))
        mirrors[ty] = [float(rt(rt(2) * sm)) if diamond else M.discrim(M.Ty(ty), args[0], sm)]
    sums = [sum(v) for v in itertools.product(p, repeat=n)]
    angles = np.sort(np.remainder(sums, 2 * np.pi))
    gaps = np.diff(np.append(angles, angles[0] + 2 * np.pi))
    sx = float(np.sin(min(2 * np.pi - float(max(gaps)), math.pi) / 2))
    x = [2 * sx if diamond else M.discrim(M.Ty("f64"), args[0], sx)]
    return [o], mirrors, x, max(1, abs(float(o)), n * math.sqrt(sum(v * v for v in p)))


def _extra_row(fx: types.ModuleType, ns: dict, item: tuple) -> list[str]:
    """One table line of an extra function; k per type from its own mirror error.

    item is the case tuple (fn, case, ints, args).
    """
    fn, case, ints, args = item
    o, mirrors, x, scale = _extra_routes(fx, ns, fn, ints, args)
    o = [mp.mpf(v) for v in o]
    errors = [
        float(max(abs(mp.mpf(float(m)) - v) for m, v in zip(mirrors[ty], o, strict=True))
              / (EPS[ty] * scale))
        for ty in ("f64", "f32")
    ]
    factors = [fx.pow2_at_least(fx.K_FACTOR * err) for err in errors]
    xok = x is not None and len(x) == len(o) and max(
        abs(float(a) - float(b)) for a, b in zip(x, o, strict=True)) <= 1e-6 * scale
    return [
        fn, case, ";".join(map(str, ints)) or "-", ";".join(repr(float(a)) for a in args) or "-",
        ";".join(mp.nstr(v, 17, min_fixed=-30, max_fixed=30) for v in o),
        repr(float(scale)), str(factors[0]), str(factors[1]), repr(errors[0]), repr(errors[1]),
        ";".join(repr(float(v)) for v in x) if xok else "-", "-",
    ]


def _write_rows(fx: types.ModuleType, cases: list, ns: dict) -> list:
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
        if fn in EXTRA:
            rows.append(_extra_row(fx, ns, (fn, case, ints, args)))
            continue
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


def upstream_reason(function: str) -> str:
    """Describe the absent independent API route without relabeling O/X as upstream."""
    return (
        f"SKIPPED: {function}: no adapter for an independently packaged API and no read locator "
        "in permitted provenance; local mpmath/numpy value routes do not establish "
        "an upstream API comparison"
    )


def annotate_upstream() -> None:
    """Migrate only upstream metadata; retain every numerical column byte for byte."""
    lines = OUT.read_text().splitlines()
    columns = lines[1].split("\t")
    function, upstream = columns.index("function"), columns.index("upstream")
    if "upstream_reason" not in columns:
        columns.append("upstream_reason")
    reason = columns.index("upstream_reason")
    rows = []
    for line in lines[2:]:
        row = line.split("\t")
        if row[upstream] != "-":
            message = "an upstream value needs an adapter with checked source provenance"
            raise ValueError(message)
        if len(row) == reason:
            row.append(upstream_reason(row[function]))
        else:
            row[reason] = upstream_reason(row[function])
        rows.append("\t".join(row))
    OUT.write_text("\n".join([lines[0], "\t".join(columns), *rows]) + "\n")
    print(f"{len(rows)} upstream reasons written; numerical columns retained")


def main() -> None:
    """Generate fresh independent oracle rows."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--annotate-upstream", action="store_true",
                    help="annotate retained rows without recomputing numerical values")
    opts = ap.parse_args()
    if opts.annotate_upstream:
        annotate_upstream()
        return
    mp.mp.dps = 60
    fx = load("gen_fixtures")
    fx.RNG = np.random.default_rng(SEED)
    cases: list = []
    _matrices(fx, cases)
    _choi_cases(fx, cases)
    _pauli_cases(fx, cases)
    _unitary_cases(fx, cases)
    _extra_cases(fx, cases)
    ns = {
        "fidelity": load("gen_fidelity"),
        "ptm": load("gen_ptm"),
        "weyl": load_prefix("gen_weyl"),
        "pdiscrim": load_prefix("gen_pdiscrim"),
        "copies": load_prefix("gen_copies"),
    }
    mp.mp.dps = 60
    rows = _write_rows(fx, cases, ns)
    for row in rows:
        row.append(upstream_reason(row[0]))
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
        "mirror_error64", "mirror_error32", "x", "upstream", "upstream_reason",
    ]
    OUT.write_text("\n".join([head, "\t".join(cols), *("\t".join(r) for r in rows)]) + "\n")
    print(f"{len(rows)} rows written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
