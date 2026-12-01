"""Write the fixtures of ricemath-diamond and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when a route finds a broken claim of the theory
(the two Choi bounds of a Pauli-diagonal map must meet), when the float mirror of a stated
method gives no value where the oracle has one, when the mirror disagrees with an error row of
a state check, or when a planned exact eigenvalue of a state is too near 0.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
S_TOL = 1e-35
X_TOL = 1e-6
K_FACTOR = 8
K_FLOOR = 32
NAN = float("nan")
INF = float("inf")
# Functions whose first float argument (the prior) the scale does not count.
SKIP_FIRST = {"helstrom_success", "unitary_discrimination_from_phases",
              "unitary_discrimination_qubit"}
# Error rows whose state checks the mirror also makes (it must give the same error).
MIRROR_ERRORS = {"psd_sqrt", "diamond_lower_at", "diamond_lower_product"}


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
M = _load("mirror")
RNG = np.random.default_rng(20261201)
PAULI = {k: np.array(v, dtype=complex) for k, v in F.PAULI.items()}


# ---- inputs (every value is an f32 value) ------------------------------------------------------


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return float(np.float32(v))


def gargs(m: np.ndarray) -> list[float]:
    """re;im pairs of a general matrix (or vector), rounded to f32."""
    return [r32(w) for z in np.asarray(m, dtype=complex).reshape(-1) for w in (z.real, z.imag)]


def hargs(m: np.ndarray) -> list[float]:
    """re;im pairs of an exactly Hermitian f32 matrix from the lower triangle of m."""
    m = np.asarray(m, dtype=np.complex128)
    low = np.tril(m, -1)
    low = np.vectorize(lambda z: complex(r32(z.real), r32(z.imag)))(low)
    h = low + low.conj().T + np.diag([r32(x) for x in m.diagonal().real])
    return gargs(h)


def reals(v: list[float] | np.ndarray) -> list[float]:
    """Real values rounded to f32."""
    return [r32(x) for x in np.asarray(v, dtype=float).reshape(-1)]


def cnormal(*shape: int) -> np.ndarray:
    """Complex standard normal samples."""
    return RNG.normal(size=shape) + 1j * RNG.normal(size=shape)


def unitary(d: int) -> np.ndarray:
    """Return a random unitary (QR of a complex normal matrix)."""
    q, r = np.linalg.qr(cnormal(d, d))
    return q * (np.diagonal(r) / np.abs(np.diagonal(r)))


def state(d: int) -> np.ndarray:
    """Return a generic full-rank state G G^dagger / Tr with G of size d x 2d."""
    g = cnormal(d, 2 * d)
    r = g @ g.conj().T
    return r / np.trace(r).real


def hermitian(d: int) -> np.ndarray:
    """Return a generic Hermitian matrix (G + G^dagger) / 2."""
    g = cnormal(d, d)
    return (g + g.conj().T) / 2


def kraus_random(d_in: int, d_out: int, m: int) -> list[np.ndarray]:
    """Return m Kraus operators (d_out x d_in) of a random channel (blocks of an isometry)."""
    q, _ = np.linalg.qr(cnormal(d_out * m, d_in))
    return [q[k * d_out:(k + 1) * d_out, :] for k in range(m)]


def choi(ks: list[np.ndarray]) -> np.ndarray:
    """Return J[(i d_out + a), (j d_out + b)] = sum_m K[a, i] conj(K[b, j])."""
    d_out, d_in = ks[0].shape
    n = d_in * d_out
    return sum(np.einsum("ai,bj->iajb", k, k.conj()).reshape(n, n) for k in ks)


def pauli(word: str) -> np.ndarray:
    """Return the matrix of a Pauli string."""
    m = np.array([[1.0 + 0j]])
    for ch in word:
        m = np.kron(m, PAULI[ch])
    return m


def pauli_channel(p: list[float]) -> list[np.ndarray]:
    """Return the Kraus operators sqrt(p_P) P of a Pauli channel."""
    n = round(math.log(len(p), 4))
    return [math.sqrt(x) * pauli(w) for x, w in zip(p, F.words(n), strict=True)]


def amp_damp(g: float) -> list[np.ndarray]:
    """Return the Kraus operators of amplitude damping."""
    return [np.array([[1, 0], [0, math.sqrt(1 - g)]]), np.array([[0, math.sqrt(g)], [0, 0]])]


def probs(m: int) -> np.ndarray:
    """Return a random probability vector of m entries (f32 values)."""
    p = RNG.random(m)
    return np.array(reals(p / p.sum()))


def nan_at(args: list[float], i: int) -> list[float]:
    """Args with a NaN at index i."""
    out = list(args)
    out[i] = NAN
    return out


def nonherm(d: int) -> list[float]:
    """Return a matrix whose upper triangle differs from the conjugate of the lower one."""
    m = np.array(hargs(hermitian(d)))
    m[2 * 1] = r32(m[2 * 1] + 0.25)
    return [float(v) for v in m]


def proj(v: list[complex], scale: float) -> np.ndarray:
    """Scale v v^dagger (exact for small Gaussian integers and a power of two)."""
    x = np.array(v, dtype=np.complex128)
    return np.outer(x, x.conj()) * scale


@dataclass
class Case:
    """One fixture row before the routes run."""

    function: str
    variant: str
    case: str
    ints: list[int]
    args: list[float]
    error: str = "-"
    o: list[float] = field(default_factory=list)
    scale: float = 1.0
    x: list[float] | None = None
    k: dict[str, int] = field(default_factory=dict)


CASES: list[Case] = []


def add(key: str, ints: list[int], args: list[float], error: str = "-") -> None:
    """Add a row; key is "function variant case"."""
    function, variant, case = key.split()
    CASES.append(Case(function, variant, case, ints, args, error))


# ---- the rows ----------------------------------------------------------------------------------


def eigen_cases() -> None:
    """Rows of hermitian_eigenvalues, hermitian_eigen and psd_sqrt."""
    for fn in ("hermitian_eigenvalues", "hermitian_eigen"):
        for d in (1, 2, 3, 4, 8, 16):
            add(f"{fn} - generic", [d], hargs(hermitian(d)))
        h = np.array(hargs(hermitian(4)))
        add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, 100)])
        add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, -100)])
        add(f"{fn} - degenerate", [4], hargs(np.eye(4)))
        near = np.diag([1, 1 + 2.0**-20, 2]).astype(complex)
        near[1, 0] = near[2, 1] = 2.0**-22
        add(f"{fn} - near", [3], hargs(near))
        add(f"{fn} - zero", [3], hargs(np.zeros((3, 3))))
        add(f"{fn} - choi", [4], hargs(choi(kraus_random(2, 2, 2)) - choi([unitary(2)])))
        add(f"{fn} - error", [0], [], "InvalidInput:d")
        add(f"{fn} - error", [17], [], "InvalidInput:d")
        add(f"{fn} - error", [3], nonherm(3), "InvalidInput:a")
        add(f"{fn} - error", [2], nan_at(hargs(state(2)), 2), "InvalidInput:a")
    fn = "psd_sqrt"
    for d in (2, 3, 4, 8):
        add(f"{fn} - generic", [d], hargs(state(d)))
    add(f"{fn} - pure", [2], hargs(proj([1, 1j], 0.5)))
    add(f"{fn} - pure", [4], hargs(proj([1, 1j, -1, 1], 0.25)))
    add(f"{fn} - singular", [4], hargs(np.diag([0.5, 0.25, 0.25, 0])))
    add(f"{fn} - zero", [2], hargs(np.zeros((2, 2))))
    add(f"{fn} - error", [2], hargs(np.diag([1, -1 / 16])), "InvalidInput:a")
    add(f"{fn} - error", [0], [], "InvalidInput:d")


def unitary_cases() -> None:
    """Rows of unitary_diamond_from_phases and unitary_diamond_qubit."""
    fn = "unitary_diamond_from_phases"
    for d in (1, 2, 3, 4, 8, 16):
        add(f"{fn} - spread", [], reals(RNG.uniform(-math.pi, math.pi, d)))
    for d in (2, 3, 5, 16):
        add(f"{fn} - arc", [], reals(0.3 + RNG.uniform(0, 2.5, d)))
    add(f"{fn} - tiny", [], reals([0.5, 0.5 + 2.0**-20]))
    add(f"{fn} - tiny", [], reals([-(2.0**-21), 2.0**-21, 0.0]))
    # Arcs near 1e-4 from phases of small magnitude: cos(a / 2) is not on the binary64 grid, so
    # a form through 1 - cos^2 loses about 8 digits here.
    add(f"{fn} - tiny", [], reals([3.1e-5, 1.37e-4]))
    add(f"{fn} - tiny", [], reals([-2.3e-5, 8.9e-5, 1.1e-5]))
    add(f"{fn} - wrap", [], reals([6.2, 0.05, 6.1]))
    add(f"{fn} - wrap", [], reals([-0.4, 0.3, -0.1, 0.2]))
    add(f"{fn} - half", [], reals([0.0, math.pi - 2.0**-20]))
    add(f"{fn} - half", [], reals([0.0, math.pi + 2.0**-20]))
    add(f"{fn} - half", [], reals([0.0, 2.0, 4.0]))
    add(f"{fn} - large", [], reals([1000.25, 1000.75, 999.5]))
    add(f"{fn} - large", [], reals([-1234.5, 2000.0]))
    add(f"{fn} - equal", [], reals([1.5, 1.5, 1.5]))
    add(f"{fn} - error", [], [], "InvalidInput:phases")
    add(f"{fn} - error", [], [0.0] * 17, "InvalidInput:phases")
    add(f"{fn} - error", [], [0.0, NAN], "InvalidInput:phases")
    add(f"{fn} - error", [], [INF], "InvalidInput:phases")
    fn = "unitary_diamond_qubit"
    for _ in range(6):
        add(f"{fn} - generic", [], gargs(unitary(2)) + gargs(unitary(2)))
    u = unitary(2)
    for t in (2.0**-12, 2.0**-20):
        axis = np.array([0.6, 0.0, 0.8])
        h = axis[0] * PAULI["X"] + axis[2] * PAULI["Z"]
        rot = math.cos(t) * np.eye(2) - 1j * math.sin(t) * h
        add(f"{fn} - near", [], gargs(u) + gargs(u @ rot))
    add(f"{fn} - phase", [], gargs(u) + gargs(np.exp(0.7j) * u))
    add(f"{fn} - exact", [], gargs(np.eye(2)) + gargs(PAULI["X"]))
    add(f"{fn} - exact", [], gargs(np.eye(2)) + gargs(np.diag([1, np.exp(0.25j * np.pi)])))
    add(f"{fn} - error", [], nan_at(gargs(np.eye(2)), 0) + gargs(np.eye(2)), "InvalidInput:u")
    add(f"{fn} - error", [], gargs(np.eye(2)) + nan_at(gargs(np.eye(2)), 1), "InvalidInput:v")
    add(f"{fn} - error", [], gargs(np.eye(2)) + gargs(2 * np.eye(2)), "InvalidInput:v")


def pauli_cases() -> None:
    """Rows of the Pauli-diagonal functions."""
    fn = "pauli_diagonal_diamond"
    for n in (1, 2, 3, 4):
        add(f"{fn} - generic", [n], reals(RNG.normal(size=4**n) / 4**n))
    add(f"{fn} - exact", [1], [0.5, -0.25, 0.125, -0.375])
    add(f"{fn} - zero", [2], [0.0] * 16)
    add(f"{fn} - error", [0], [1.0], "InvalidInput:n")
    add(f"{fn} - error", [5], [1.0], "InvalidInput:n")
    add(f"{fn} - error", [1], [1.0, 0.0, 0.0], "InvalidInput:c")
    add(f"{fn} - error", [1], [1.0, NAN, 0.0, 0.0], "InvalidInput:c")
    fn = "pauli_channel_diamond"
    for n in (1, 2, 3):
        m = 4**n
        add(f"{fn} - generic", [n], list(probs(m)) + list(probs(m)))
    p = probs(4)
    add(f"{fn} - equal", [1], list(p) + list(p))
    q = p.copy()
    q[0] = r32(q[0] + 2.0**-20)
    q[1] = r32(q[1] - 2.0**-20)
    add(f"{fn} - near", [1], list(p) + list(q))
    add(f"{fn} - exact", [1], [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0])
    add(f"{fn} - error", [3], [0.25] * 8, "InvalidInput:p")
    add(f"{fn} - error", [1], [0.25] * 4 + [0.5] * 3, "InvalidInput:q")
    add(f"{fn} - error", [1], [1.5, -0.5, 0.0, 0.0] + [0.25] * 4, "InvalidInput:p")
    add(f"{fn} - error", [1], [0.25] * 4 + [0.25, 0.25, NAN, 0.25], "InvalidInput:q")
    fn = "qubit_ptm_diamond"
    for _ in range(5):
        add(f"{fn} - generic", [], reals(RNG.uniform(-1, 1, 6)))
    add(f"{fn} - exact", [], [1.0, 1.0, 1.0, 0.5, 0.5, 0.5])
    add(f"{fn} - exact", [], [1.0, -1.0, -1.0, 1.0, 1.0, 1.0])
    add(f"{fn} - near", [], reals([0.5, 0.25, -0.125, 0.5 + 2.0**-20, 0.25, -0.125]))
    add(f"{fn} - error", [], [1.0, 1.0], "InvalidInput:a")
    add(f"{fn} - error", [], [1.0, 1.0, 1.0, 1.0, INF, 1.0], "InvalidInput:b")
    fn = "depolarizing_diamond"
    for d in (1, 2, 3, 4, 8, 16):
        add(f"{fn} - generic", [d], reals(RNG.random(2)))
    add(f"{fn} - exact", [2], [0.0, 1.0])
    add(f"{fn} - near", [4], reals([0.5, 0.5 + 2.0**-20]))
    add(f"{fn} - error", [0], [0.0, 1.0], "InvalidInput:d")
    add(f"{fn} - error", [17], [0.0, 1.0], "InvalidInput:d")
    add(f"{fn} - error", [2], [NAN, 1.0], "InvalidInput:p")
    add(f"{fn} - error", [2], [0.5, -INF], "InvalidInput:q")


def norm_cases() -> None:
    """Rows of trace_norm, operator_norm, helstrom_success."""
    for fn in ("trace_norm", "operator_norm"):
        for d in (1, 2, 3, 4, 8, 16):
            add(f"{fn} - generic", [d], hargs(hermitian(d)))
        add(f"{fn} - rank1", [4], hargs(proj([1, 1j, -1, 1], 0.25)))
        add(f"{fn} - choi", [4], hargs(choi([unitary(2)]) - choi([unitary(2)])))
        h = np.array(hargs(hermitian(4)))
        add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, 60)])
        add(f"{fn} - scaled", [4], [float(v) for v in np.ldexp(h, -60)])
        add(f"{fn} - zero", [2], [0.0] * 8)
        add(f"{fn} - error", [0], [], "InvalidInput:d")
        add(f"{fn} - error", [3], nonherm(3), "InvalidInput:a")
    fn = "helstrom_success"
    for d in (2, 3, 4):
        for w in (0.5, 0.25):
            add(f"{fn} - generic", [d], [w, *hargs(state(d)), *hargs(state(d))])
    r = state(2)
    for w in (0.0, 0.5, 0.75, 1.0):
        add(f"{fn} - equal", [2], [w, *hargs(r), *hargs(r)])
    add(f"{fn} - orthogonal", [2], [0.5, *hargs(proj([1, 0], 1)), *hargs(proj([0, 1], 1))])
    add(f"{fn} - error", [2], [1.5, *hargs(r), *hargs(r)], "InvalidInput:prior")
    add(f"{fn} - error", [0], [0.5], "InvalidInput:d")
    add(f"{fn} - error", [3], [0.5, *nonherm(3), *hargs(state(3))], "InvalidInput:rho")
    add(f"{fn} - error", [2], [0.5, *hargs(r), *nan_at(hargs(r), 0)], "InvalidInput:sigma")


def choi_cases() -> None:
    """Rows of choi_from_kraus, choi_of_unitary, choi_output_trace."""
    fn = "choi_from_kraus"
    for d_in, d_out, m in ((1, 2, 1), (2, 1, 2), (2, 2, 1), (2, 2, 3), (2, 4, 2), (4, 2, 2),
                           (3, 3, 2), (4, 4, 1)):
        add(f"{fn} - generic", [d_in, d_out], [v for k in kraus_random(d_in, d_out, m)
                                               for v in gargs(k)])
    add(f"{fn} - exact", [2, 2], [v for k in pauli_channel([0.5, 0.25, 0.125, 0.125])
                                  for v in gargs(k)])
    add(f"{fn} - error", [0, 2], [1.0, 0.0], "InvalidInput:d_in")
    add(f"{fn} - error", [2, 17], [1.0, 0.0], "InvalidInput:d_out")
    add(f"{fn} - error", [4, 5], [1.0, 0.0], "InvalidInput:d_out")
    add(f"{fn} - error", [2, 2], gargs(np.eye(2))[:6], "InvalidInput:kraus")
    add(f"{fn} - error", [2, 2], [], "InvalidInput:kraus")
    add(f"{fn} - error", [2, 2], nan_at(gargs(np.eye(2)), 0), "InvalidInput:kraus")
    fn = "choi_of_unitary"
    for d in (1, 2, 3, 4):
        add(f"{fn} - generic", [d], gargs(unitary(d)))
    add(f"{fn} - exact", [2], gargs(PAULI["Y"]))
    add(f"{fn} - error", [5], gargs(unitary(5)), "InvalidInput:d")
    add(f"{fn} - error", [2], gargs(2 * np.eye(2)), "InvalidInput:u")
    fn = "choi_output_trace"
    for d_in, d_out in ((2, 2), (2, 4), (4, 2), (3, 3), (1, 4)):
        add(f"{fn} - channel", [d_in, d_out], hargs(choi(kraus_random(d_in, d_out, 2))))
        add(f"{fn} - generic", [d_in, d_out], gargs(cnormal(d_in * d_out, d_in * d_out)))
    add(f"{fn} - error", [0, 2], [], "InvalidInput:d_in")
    add(f"{fn} - error", [2, 2], gargs(cnormal(3, 3)), "InvalidInput:j")
    add(f"{fn} - error", [2, 2], nan_at(gargs(cnormal(4, 4)), 7), "InvalidInput:j")


def channel_pairs() -> list[tuple[str, list[int], np.ndarray, np.ndarray]]:
    """Return (case, dims, J1, J2) pairs of channels for the bounds."""
    out = []
    for d_in, d_out in ((2, 2), (2, 4), (4, 2), (4, 4), (1, 4), (2, 1)):
        out.append(("generic", [d_in, d_out], choi(kraus_random(d_in, d_out, 2)),
                    choi(kraus_random(d_in, d_out, 3))))
    out.append(("unitary", [2, 2], choi([unitary(2)]), choi([unitary(2)])))
    out.append(("unitary", [4, 4], choi([np.eye(4)]), choi([unitary(4)])))
    out.append(("pauli", [2, 2], choi(pauli_channel([0.5, 0.25, 0.125, 0.125])),
                choi(pauli_channel([0.25, 0.25, 0.25, 0.25]))))
    p2 = [1 / 16] * 16
    q2 = [0.25, *([0.75 / 15] * 15)]
    out.append(("pauli", [4, 4], choi(pauli_channel(p2)), choi(pauli_channel(q2))))
    out.append(("damping", [2, 2], choi([np.eye(2)]), choi(amp_damp(0.25))))
    return out


def bounds_cases() -> None:
    """Rows of diamond_bounds and diamond_distance_bounds."""
    for case, dims, j1, j2 in channel_pairs():
        add(f"diamond_bounds - {case}", dims, hargs(j1 - j2))
        add(f"diamond_distance_bounds - {case}", dims, hargs(j1) + hargs(j2))
    j = choi(kraus_random(2, 2, 2)) - choi(kraus_random(2, 2, 1))
    h = np.array(hargs(j))
    add("diamond_bounds - scaled", [2, 2], [float(v) for v in np.ldexp(h, 60)])
    add("diamond_bounds - scaled", [2, 2], [float(v) for v in np.ldexp(h, -60)])
    add("diamond_bounds - zero", [2, 2], [0.0] * 32)
    add("diamond_bounds - single", [2, 2], hargs(choi(kraus_random(2, 2, 2))))
    for fn, extra in (("diamond_bounds", []), ("diamond_distance_bounds", hargs(np.eye(4)))):
        add(f"{fn} - error", [0, 2], [], "InvalidInput:d_in")
        add(f"{fn} - error", [4, 8], [], "InvalidInput:d_out")
        add(f"{fn} - error", [2, 2], nan_at(hargs(np.eye(4)), 5) + extra,
            "InvalidInput:j" if not extra else "InvalidInput:j1")
        add(f"{fn} - error", [2, 2], nonherm(4) + extra, "InvalidInput:j" if not extra
            else "InvalidInput:j1")
    add("diamond_distance_bounds - error", [2, 2], hargs(np.eye(4)) + nonherm(4),
        "InvalidInput:j2")


def witness_cases() -> None:
    """Rows of diamond_lower_at and diamond_lower_product."""
    for case, dims, j1, j2 in channel_pairs():
        d_in = dims[0]
        if d_in == 1:
            continue
        j = hargs(j1 - j2)
        add(f"diamond_lower_at - {case}", dims, j + hargs(np.eye(d_in) / d_in))
        add(f"diamond_lower_at - {case}", dims, j + hargs(state(d_in)))
        v = cnormal(d_in)
        v = v / np.linalg.norm(v)
        add(f"diamond_lower_product - {case}", dims, j + gargs(v))
    j = hargs(choi([np.eye(2)]) - choi([unitary(2)]))
    add("diamond_lower_at - pure", [2, 2], j + hargs(proj([1, 1j], 0.5)))
    add("diamond_lower_at - pure", [2, 2], j + hargs(proj([1, 0], 1)))
    add("diamond_lower_product - exact", [2, 2], j + gargs(np.array([1, 0])))
    sig = hargs(state(2))
    add("diamond_lower_at - error", [0, 2], sig, "InvalidInput:d_in")
    add("diamond_lower_at - error", [2, 2], nan_at(j, 3) + sig, "InvalidInput:j")
    add("diamond_lower_at - error", [2, 2], j + hargs(2 * state(2)), "InvalidInput:sigma")
    add("diamond_lower_at - error", [2, 2], j + hargs(np.diag([1.25, -0.25])),
        "InvalidInput:sigma")
    add("diamond_lower_at - error", [2, 2], j + nonherm(2), "InvalidInput:sigma")
    add("diamond_lower_product - error", [2, 2], j + gargs(np.array([1, 1])),
        "InvalidInput:ket")
    add("diamond_lower_product - error", [2, 2], j + gargs(np.array([1])), "InvalidInput:ket")
    add("diamond_lower_product - error", [2, 4], j + gargs(np.array([1, 0])), "InvalidInput:j")


def discrim_cases() -> None:
    """Rows of the unitary discrimination functions."""
    fn = "unitary_discrimination_from_phases"
    for w in (0.0, 0.25, 0.5, 0.75, 1.0):
        add(f"{fn} - generic", [], [w, *reals(RNG.uniform(0, 2, 3))])
    add(f"{fn} - generic", [], [r32(0.3), *reals(RNG.uniform(-math.pi, math.pi, 8))])
    add(f"{fn} - tiny", [], [0.5, *reals([0.25, 0.25 + 2.0**-20])])
    add(f"{fn} - tiny", [], [r32(0.375), *reals([0.25, 0.25 + 2.0**-20])])
    add(f"{fn} - tiny", [], [0.5, *reals([3.1e-5, 1.37e-4])])
    add(f"{fn} - half", [], [0.5, 0.0, r32(math.pi)])
    add(f"{fn} - error", [], [-0.25, 0.0, 1.0], "InvalidInput:prior")
    add(f"{fn} - error", [], [NAN, 0.0, 1.0], "InvalidInput:prior")
    add(f"{fn} - error", [], [0.5], "InvalidInput:phases")
    fn = "unitary_discrimination_qubit"
    for w in (0.5, 0.25, 0.75):
        add(f"{fn} - generic", [], [w, *gargs(unitary(2)), *gargs(unitary(2))])
    u = unitary(2)
    rot = np.diag([np.exp(-1j * 2.0**-20), np.exp(1j * 2.0**-20)])
    add(f"{fn} - near", [], [0.5, *gargs(u), *gargs(u @ rot)])
    add(f"{fn} - exact", [], [0.5, *gargs(np.eye(2)), *gargs(PAULI["Z"])])
    add(f"{fn} - error", [], [2.0, *gargs(u), *gargs(u)], "InvalidInput:prior")
    add(f"{fn} - error", [], [0.5, *gargs(2 * u), *gargs(u)], "InvalidInput:u")


def twirl_cases() -> None:
    """Rows of pauli_twirl and average_gate_fidelity."""
    fn = "pauli_twirl"
    for n in (1, 2):
        d = 2**n
        add(f"{fn} - generic", [n], hargs(choi(kraus_random(d, d, 3))))
        add(f"{fn} - unitary", [n], hargs(choi([unitary(d)])))
    add(f"{fn} - exact", [1], hargs(choi(pauli_channel([0.5, 0.25, 0.125, 0.125]))))
    add(f"{fn} - exact", [1], hargs(choi([np.diag([1, np.exp(0.25j * np.pi)])])))
    add(f"{fn} - damping", [1], hargs(choi(amp_damp(0.25))))
    add(f"{fn} - error", [0], [], "InvalidInput:n")
    add(f"{fn} - error", [3], [], "InvalidInput:n")
    add(f"{fn} - error", [1], nonherm(4), "InvalidInput:j")
    add(f"{fn} - error", [1], hargs(np.eye(2)), "InvalidInput:j")
    fn = "average_gate_fidelity"
    for d in (1, 2, 3, 4):
        add(f"{fn} - generic", [d], hargs(choi(kraus_random(d, d, 2))))
    add(f"{fn} - exact", [2], hargs(choi([np.eye(2)])))
    add(f"{fn} - exact", [2], hargs(choi(pauli_channel([0.5, 0.25, 0.125, 0.125]))))
    add(f"{fn} - unitary", [3], hargs(choi([unitary(3)])))
    add(f"{fn} - error", [0], [], "InvalidInput:d")
    add(f"{fn} - error", [5], [], "InvalidInput:d")
    add(f"{fn} - error", [2], hargs(np.eye(2)), "InvalidInput:j")


# ---- routes, scales, tolerance factors -------------------------------------------------------


def scale_of(c: Case, o: list[float]) -> float:
    """max(1, max |o_i|, the 2-norm of the float arguments (without a leading prior))."""
    a = c.args[1:] if c.function in SKIP_FIRST else c.args
    norm = math.sqrt(math.fsum(v * v for v in a))
    return max([1.0, norm, *[abs(v) for v in o]])


def check_eigen_gap(c: Case) -> None:
    """Stop when a state input has an exact eigenvalue in (0, 2^-12 max]."""
    if c.function == "psd_sqrt":
        m = F.herm(c.args, c.ints[0])
    elif c.function == "diamond_lower_at":
        big = c.ints[0] * c.ints[1]
        m = F.herm(c.args[2 * big * big:], c.ints[0])
    else:
        return
    vals = F.eigh(m)[0]
    top = max(abs(v) for v in vals)
    for v in vals:
        if abs(v) > F.TINY * max(top, 1) and abs(v) <= mp.mpf(2) ** -12 * top:
            msg = f"{c.function} {c.case}: eigenvalue {v} too near 0"
            raise SystemExit(msg)


def mirror_error(c: Case, ty: str) -> float:
    """Return the largest error of the mirror in units of eps * scale; stop when it has no value."""
    try:
        m = M.run(c.function, c.variant, c.ints, c.args, ty)
    except (M.NoValueError, M.InvalidInputError) as e:
        msg = f"mirror {ty} gives no value: {c.function} {c.case} {c.ints}: {e!r}"
        raise SystemExit(msg) from e
    if len(m) != len(c.o) or not all(math.isfinite(v) for v in m):
        msg = f"mirror {ty} result has the wrong shape: {c.function} {c.case}"
        raise SystemExit(msg)
    eps = float(np.finfo(np.float32 if ty == "f32" else np.float64).eps)
    return max(abs(a - b) for a, b in zip(m, c.o, strict=True)) / (eps * c.scale)


def is_hermitian(args: list[float], d: int) -> bool:
    """Return True when the re;im pairs are an exactly Hermitian d x d matrix."""
    m = np.array(args[: 2 * d * d])
    z = (m[0::2] + 1j * m[1::2]).reshape(d, d)
    return bool(np.all(z == z.conj().T))


def check_error_row(c: Case) -> None:
    """Stop when the mirror misses the error of a state check row (a, sigma, ket)."""
    name = c.error.split(":")[-1]
    if c.function not in MIRROR_ERRORS or name not in {"a", "sigma", "ket"}:
        return
    if c.function != "psd_sqrt":
        big = c.ints[0] * c.ints[1]
        rest = c.args[2 * big * big:]
        if c.function == "diamond_lower_at" and not is_hermitian(rest, c.ints[0]):
            return
        if c.function == "diamond_lower_product" and len(rest) != 2 * c.ints[0]:
            return
    for ty in ("f32", "f64"):
        try:
            M.run(c.function, c.variant, c.ints, c.args, ty)
        except M.InvalidInputError as e:
            if str(e) == name:
                continue
        msg = f"{c.function} {c.case}: the mirror {ty} does not give {c.error}"
        raise SystemExit(msg)


def run_case(c: Case) -> float:
    """Compute o, x and the scale of a value row; return the O-S difference / scale."""
    o_fn, s_fn = F.ROUTES[c.function]
    check_eigen_gap(c)
    ov = o_fn(c.variant, c.ints, c.args)
    sv = s_fn(c.variant, c.ints, c.args)
    c.o = [float(v) for v in ov]
    c.scale = scale_of(c, c.o)
    if len(ov) != len(sv):
        msg = f"routes O and S give different lengths: {c.function} {c.case}"
        raise SystemExit(msg)
    diff = max(abs(mp.mpf(a) - mp.mpf(b)) for a, b in zip(ov, sv, strict=True)) / c.scale
    if diff > S_TOL:
        msg = f"routes O and S differ: {c.function} {c.case} {c.ints}: {diff}"
        raise SystemExit(msg)
    x = F.XROUTES[c.function](c.variant, c.ints, c.args)
    if len(x) == len(c.o) and max(abs(a - b) for a, b in zip(x, c.o, strict=True)) <= (
            X_TOL * c.scale):
        c.x = x
    return float(diff)


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two at least v (at least K_FLOOR)."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


@dataclass
class Stats:
    """Numbers for the fixture header."""

    os_diff: float = 0.0
    x_dropped: int = 0
    worst: dict[str, dict[str, tuple[float, str]]] = field(default_factory=dict)


def tolerance_factors(stats: Stats) -> None:
    """Set k per (function, variant, case) and type from the mirror errors."""
    groups: dict[tuple[str, str, str], list[Case]] = {}
    for c in CASES:
        if c.error == "-":
            groups.setdefault((c.function, c.variant, c.case), []).append(c)
    for ty in ("f32", "f64"):
        worst = stats.worst.setdefault(ty, {})
        for key, rows in groups.items():
            err = max(mirror_error(c, ty) for c in rows)
            k = pow2_at_least(K_FACTOR * err)
            for c in rows:
                c.k[ty] = k
            if err > worst.get(key[0], (-1.0, ""))[0]:
                worst[key[0]] = (err, key[2])


def fmt(v: float) -> str:
    """Shortest round-trip text of a float."""
    return repr(float(v))


def row_text(c: Case, ty: str) -> str:
    """One data line."""
    ints = ";".join(str(i) for i in c.ints) or "-"
    args = ";".join(fmt(v) for v in c.args) or "-"
    if c.error != "-":
        return f"{c.function}\t{c.variant}\t{c.case}\t{ints}\t{args}\t{c.error}\t-\t-\t-\t-"
    x = ";".join(fmt(v) for v in c.x) if c.x is not None else "-"
    return "\t".join([c.function, c.variant, c.case, ints, args, "-",
                      ";".join(fmt(v) for v in c.o), fmt(c.scale), str(c.k[ty]), x])


def header(ty: str, n: int, date: str, stats: Stats) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if ty == "f32" else "2^-52"
    worst = ", ".join(f"{f} {e:.1f} ({case})" for f, (e, case) in sorted(stats.worst[ty].items()))
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        f"# file: {ty} values of every function of the plan; {n} rows; eps = {eps}",
        ("# inputs: every argument is an f32 value (both files hold the same inputs); route O:"
         f" mpmath {mp.__version__} at {DIGITS} digits; an oracle value is the nearest binary64"
         " value"),
        ("# columns: ints: the integer arguments in the order of the signature (';' between them,"
         " '-': none); args: the float arguments in the order of the signature, a complex matrix"
         " or vector as re;im pairs in row-major order; variant: '-' (not used); case: the input"
         " family"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
         " values ';' between them (a complex result as re;im pairs in row-major order;"
         " the bounds as lower;upper)"),
        ("# route O check: max over i of |y_i - o_i| <= k * eps * scale. scale: max(1, max |o_i|,"
         " the 2-norm of the float arguments, without the leading prior of helstrom_success and"
         " the unitary_discrimination functions)"),
        (f"# k: the smallest power of two >= {K_FACTOR} * (largest error of the float mirror of"
         " the stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per"
         f" function, variant and case, at least {K_FLOOR}"),
        ("# x (route X): numpy in float64 ('-': none, or dropped: farther than"
         f" {X_TOL} * scale from o); check max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"),
        f"# largest difference of routes O and S (units of scale): {stats.os_diff:.3g}",
        f"# largest error of the float mirror per function (units of eps * scale; case): {worst}",
        f"# x values dropped: {stats.x_dropped}",
    ]


def sha(path: pathlib.Path) -> str:
    """sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    """Build the rows, run the routes, write the files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    eigen_cases()
    unitary_cases()
    pauli_cases()
    norm_cases()
    choi_cases()
    bounds_cases()
    witness_cases()
    discrim_cases()
    twirl_cases()
    stats = Stats()
    for c in CASES:
        if c.error == "-":
            stats.os_diff = max(stats.os_diff, run_case(c))
            stats.x_dropped += c.x is None
        else:
            check_error_row(c)
    tolerance_factors(stats)
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for ty, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        lines = [*header(ty, len(CASES), date, stats), "\t".join(COLUMNS)]
        lines += [row_text(c, ty) for c in CASES]
        (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        counts[name] = len(CASES)
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows"
                 " (0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by"
                 " tools/check_fixtures.py.")]
    manifest += [f"{sha(FIX / n)}  {r}  tests/fixtures/{n}" for n, r in counts.items()]
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print(f"wrote {len(CASES)} rows per file; O-S {stats.os_diff:.3g};"
          f" x dropped {stats.x_dropped}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
