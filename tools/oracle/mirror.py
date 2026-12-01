"""A float32 and float64 mirror (numpy) of the stated methods of ricemath-diamond.

The mirror follows the method of each function as the crate (or the stub module doc) states
it, in the same type: the Jacobi iteration of the eigen module, the eigenvalue cutoff, the
sums and products. Its error against the oracle sets the tolerance factor k of each fixture
row. It is not code under test, and it is not a validation route.
"""

import math

import numpy as np

MAX_SWEEPS = 64
PAULI_MATS = {
    "I": ((1, 0), (0, 1)),
    "X": ((0, 1), (1, 0)),
    "Y": ((0, -1j), (1j, 0)),
    "Z": ((1, 0), (0, -1)),
}


class NoValueError(Exception):
    """The method gives Error::NoValue."""


class InvalidInputError(Exception):
    """The method gives Error::InvalidInput (the name is the message)."""


class Ty:
    """The float type of a mirror run: real and complex numpy types and the epsilon."""

    def __init__(self, name: str) -> None:
        """Set the types of f32 or f64."""
        self.rt = np.float32 if name == "f32" else np.float64
        self.ct = np.complex64 if name == "f32" else np.complex128
        self.eps = self.rt(np.finfo(self.rt).eps)

    def real(self, v: float) -> np.floating:
        """Return v in the real type."""
        return self.rt(v)


def cmat(t: Ty, args: list[float], d: int) -> np.ndarray:
    """Return a d x d complex matrix from re;im pairs in row-major order."""
    a = np.array(args[: 2 * d * d], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct).reshape(d, d)


def cvec(t: Ty, args: list[float], n: int) -> np.ndarray:
    """Return a complex vector of n entries from re;im pairs."""
    a = np.array(args[: 2 * n], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct)


def flat(z: np.ndarray) -> list[float]:
    """Return re;im pairs of a complex array in row-major order."""
    out = []
    for v in np.asarray(z).reshape(-1):
        out += [float(v.real), float(v.imag)]
    return out


def lower(t: Ty, a: np.ndarray) -> np.ndarray:
    """Return the Hermitian matrix of the lower triangle and the real diagonal of a."""
    w = np.tril(a, -1)
    w = w + w.conj().T + np.diag(a.diagonal().real.astype(t.rt)).astype(t.ct)
    return w.astype(t.ct)


def rotate(t: Ty, w: np.ndarray, v: np.ndarray | None, p: int, q: int) -> None:
    """Apply one Jacobi rotation in the plane (p, q) to w (and to the columns of v)."""
    one = t.real(1)
    apq = w[p, q]
    g = t.real(np.hypot(t.real(apq.real), t.real(apq.imag)))
    if g == 0:
        return
    tau = (t.real(w[q, q].real) - t.real(w[p, p].real)) / (g + g)
    with np.errstate(over="ignore"):
        tt = one / (abs(tau) + np.sqrt(one + tau * tau))
    if tau < 0:
        tt = -tt
    c = one / np.sqrt(one + tt * tt)
    s = tt * c
    phc = t.ct(complex(apq.real / g, -(apq.imag / g)))
    tg = tt * g
    wpp, wqq = t.real(w[p, p].real) - tg, t.real(w[q, q].real) + tg
    x = w[:, p].copy()
    y = phc * w[:, q]
    xn = x * c - y * s
    yn = x * s + y * c
    keep = np.ones(w.shape[0], dtype=bool)
    keep[[p, q]] = False
    w[keep, p] = xn[keep]
    w[keep, q] = yn[keep]
    w[p, keep] = xn[keep].conj()
    w[q, keep] = yn[keep].conj()
    w[p, p], w[q, q], w[p, q], w[q, p] = wpp, wqq, 0, 0
    if v is not None:
        x = v[:, p].copy()
        y = phc * v[:, q]
        v[:, p] = x * c - y * s
        v[:, q] = x * s + y * c
    return


def jacobi(t: Ty, a: np.ndarray, *, vectors: bool) -> tuple[np.ndarray, np.ndarray | None]:
    """Return the eigenvalues (ascending) and the eigenvectors of the lower triangle of a."""
    d = a.shape[0]
    m = max(max(abs(t.real(z.real)), abs(t.real(z.imag))) for z in np.tril(a).reshape(-1))
    v = np.eye(d, dtype=t.ct) if vectors else None
    if m == 0:
        return np.zeros(d, dtype=t.rt), v
    e = math.frexp(float(m))[1]
    tl = np.tril(a)
    re = np.ldexp(tl.real.astype(t.rt), -e).astype(t.rt)
    im = np.ldexp(tl.imag.astype(t.rt), -e).astype(t.rt)
    w = lower(t, (re + 1j * im).astype(t.ct))
    fro2 = t.real(np.sum(w.real.astype(t.rt) ** 2 + w.imag.astype(t.rt) ** 2))
    tol = t.eps * t.eps * fro2
    for sweep in range(MAX_SWEEPS + 1):
        off = w - np.diag(w.diagonal())
        off2 = t.real(np.sum(off.real.astype(t.rt) ** 2 + off.imag.astype(t.rt) ** 2))
        if off2 <= tol:
            break
        if sweep == MAX_SWEEPS:
            raise NoValueError
        for p in range(d - 1):
            for q in range(p + 1, d):
                rotate(t, w, v, p, q)
    vals = np.ldexp(w.diagonal().real.astype(t.rt), e)
    order = np.argsort(vals, kind="stable")
    return vals[order], (v[:, order] if v is not None else None)


def cutoff(t: Ty, d: int, vals: np.ndarray) -> np.floating:
    """Return 8 d eps max |lambda|: eigenvalues at most this in modulus count as 0."""
    return t.real(8 * d) * t.eps * t.real(np.max(np.abs(vals)))


def psd_parts(t: Ty, a: np.ndarray, name: str) -> tuple[np.ndarray, np.ndarray]:
    """Return the eigenvalues (0 below the cutoff) and vectors of a PSD matrix."""
    vals, v = jacobi(t, a, vectors=True)
    c = cutoff(t, a.shape[0], vals)
    if np.any(vals < -c):
        raise InvalidInputError(name)
    return np.where(vals > c, vals, t.real(0)).astype(t.rt), v


def psd_sqrt(t: Ty, a: np.ndarray, name: str = "a") -> np.ndarray:
    """Return the PSD square root by the eigen decomposition with the cutoff."""
    vals, v = psd_parts(t, a, name)
    mu = np.sqrt(vals).astype(t.rt)
    return ((v * mu) @ v.conj().T).astype(t.ct)



def herm(t: Ty, args: list[float], d: int) -> np.ndarray:
    """Return the Hermitian view (lower triangle, real diagonal) of a d x d argument."""
    return lower(t, cmat(t, args, d))


def csum(t: Ty, terms: list) -> np.complexfloating:
    """Return a sequential complex sum in the type."""
    s = t.ct(0)
    for z in terms:
        s = t.ct(s + t.ct(z))
    return s


def rsum(t: Ty, terms: list) -> np.floating:
    """Return a sequential real sum in the type."""
    s = t.real(0)
    for z in terms:
        s = t.real(s + t.real(z))
    return s


def trace_norm_of(t: Ty, m: np.ndarray) -> np.floating:
    """Return sum |lambda_k| (k ascending) of the Hermitian view of m."""
    vals, _ = jacobi(t, lower(t, m), vectors=False)
    return rsum(t, [abs(v) for v in vals])


def abs_matrix(t: Ty, vals: np.ndarray, v: np.ndarray) -> np.ndarray:
    """Return A_xy = sum_k |lambda_k| (v_xk conj(v_yk)), k ascending."""
    n = v.shape[0]
    out = np.zeros((n, n), dtype=t.ct)
    for x in range(n):
        for y in range(n):
            out[x, y] = csum(t, [t.ct(v[x, k] * np.conj(v[y, k])) * t.real(abs(vals[k]))
                                 for k in range(n)])
    return out


def bounds_of(t: Ty, j: np.ndarray, d_in: int, d_out: int) -> list[float]:
    """Return [lower, upper] by the method of the bounds module."""
    vals, v = jacobi(t, lower(t, j), vectors=True)
    lo = t.real(rsum(t, [abs(x) for x in vals]) / t.real(d_in))
    a = abs_matrix(t, vals, v)
    r = np.zeros((d_in, d_in), dtype=t.ct)
    for i in range(d_in):
        for k in range(d_in):
            r[i, k] = csum(t, [a[i * d_out + aa, k * d_out + aa] for aa in range(d_out)])
    rv, _ = jacobi(t, r, vectors=False)
    return [float(lo), float(max(rv[-1], lo))]


def half_arc_sine(t: Ty, phases: list[float]) -> np.floating:
    """Return sin(a / 2) or 1 by the method of the unitary module doc."""
    tau = t.real(2 * math.pi)
    x = []
    for phase in phases:
        th = t.real(phase)
        r = t.real(th - tau * t.real(np.floor(t.real(th / tau))))
        if r >= tau or r < 0:
            r = t.real(0)
        x.append(r)
    x.sort()
    n = len(x)
    best, at = t.real(t.real(x[0] + tau) - x[-1]), n - 1
    for k in range(n - 1):
        g = t.real(x[k + 1] - x[k])
        if g > best:
            best, at = g, k
    a = t.real(x[-1] - x[0]) if at == n - 1 else t.real(t.real(x[at] + tau) - x[at + 1])
    if a >= t.real(math.pi):
        return t.real(1)
    return t.real(np.sin(t.real(a * t.real(0.5))))


def qubit_half_gap(t: Ty, u: np.ndarray, v: np.ndarray) -> np.floating:
    """Return min(1, sqrt(|e e + 4 w01 w10|) / 2) by the method of the unitary module doc."""
    def w(i: int, j: int) -> np.complexfloating:
        return t.ct(t.ct(np.conj(u[0, i]) * v[0, j]) + t.ct(np.conj(u[1, i]) * v[1, j]))
    e = t.ct(w(0, 0) - w(1, 1))
    p = t.ct(w(0, 1) * w(1, 0))
    z = t.ct(t.ct(e * e) + t.ct(p * t.real(4)))
    s = t.real(t.real(np.sqrt(t.real(np.hypot(t.real(z.real), t.real(z.imag))))) * t.real(0.5))
    return min(s, t.real(1))


def discrim(t: Ty, w: float, s: np.floating) -> float:
    """Return min(1, (1 + sqrt(g g + 4 (w q) (s s))) / 2) with q = 1 - w, g = w - q."""
    w = t.real(w)
    q = t.real(1 - w)
    g = t.real(w - q)
    tt = t.real(t.real(w * q) * t.real(s * s))
    dd = t.real(np.sqrt(t.real(t.real(g * g) + t.real(tt * t.real(4)))))
    return float(min(t.real(t.real(1 + dd) * t.real(0.5)), t.real(1)))


def pauli_vec(t: Ty, word: str) -> np.ndarray:
    """Return v with v[i d + a] = P[a, i] of a Pauli string."""
    p = np.array([[1]], dtype=t.ct)
    for ch in word:
        p = np.kron(p, np.array(PAULI_MATS[ch], dtype=t.ct)).astype(t.ct)
    return p.T.reshape(-1).astype(t.ct)


def words(n: int) -> list[str]:
    """Return the Pauli strings in index order."""
    out = [""]
    for _ in range(n):
        out = [w + c for w in out for c in "IXYZ"]
    return out


def _eig(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    vals, _ = jacobi(t, cmat(t, a, ints[0]), vectors=False)
    return [float(x) for x in vals]


def _sqrt(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    return flat(psd_sqrt(t, cmat(t, a, ints[0])))


def _uphases(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(t.real(2) * half_arc_sine(t, a))]


def _uqubit(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(t.real(2) * qubit_half_gap(t, cmat(t, a, 2), cmat(t, a[8:], 2)))]


def _pdiag(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [float(rsum(t, [abs(t.real(x)) for x in a]))]


def _pchan(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    m = 4 ** ints[0]
    return [float(rsum(t, [abs(t.real(t.real(x) - t.real(y)))
                           for x, y in zip(a[:m], a[m:2 * m], strict=True)]))]


def _ptm(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    x, y, z = (t.real(t.real(a[k]) - t.real(a[3 + k])) for k in range(3))
    s = rsum(t, [abs(t.real(t.real(x + y) + z)), abs(t.real(t.real(x - y) - z)),
                 abs(t.real(t.real(y - x) - z)), abs(t.real(t.real(z - x) - y))])
    return [float(t.real(s * t.real(0.25)))]


def _depol(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    g = abs(t.real(t.real(a[0]) - t.real(a[1])))
    f = t.real(d * d)
    return [float(t.real(t.real(g + g) * t.real(t.real(f - 1) / f)))]


def _tnorm(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    return [float(trace_norm_of(t, cmat(t, a, ints[0])))]


def _opnorm(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    vals, _ = jacobi(t, cmat(t, a, ints[0]), vectors=False)
    return [float(max(abs(vals[0]), abs(vals[-1])))]


def _helstrom(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    w = t.real(a[0])
    rho = herm(t, a[1:], d)
    sigma = herm(t, a[1 + 2 * d * d:], d)
    m = (rho * w - sigma * t.real(1 - w)).astype(t.ct)
    tn = trace_norm_of(t, m)
    return [float(min(t.real(t.real(1 + tn) * t.real(0.5)), t.real(1)))]


def kraus_list(t: Ty, a: list[float], d_in: int, d_out: int) -> list[np.ndarray]:
    """Return the Kraus operators (d_out x d_in)."""
    n = d_in * d_out
    z = np.array(a, dtype=t.rt)
    z = (z[0::2] + 1j * z[1::2]).astype(t.ct)
    return [z[m * n:(m + 1) * n].reshape(d_out, d_in) for m in range(len(z) // n)]


def _choi(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d_in, d_out = ints
    ks = kraus_list(t, a, d_in, d_out)
    big = d_in * d_out
    j = np.zeros((big, big), dtype=t.ct)
    for i in range(d_in):
        for aa in range(d_out):
            for k in range(d_in):
                for b in range(d_out):
                    j[i * d_out + aa, k * d_out + b] = csum(
                        t, [t.ct(op[aa, i] * np.conj(op[b, k])) for op in ks])
    return flat(j)


def _choi_u(t: Ty, ints: list[int], a: list[float], v: str) -> list[float]:
    return _choi(t, [ints[0], ints[0]], a, v)


def _ptr(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d_in, d_out = ints
    j = cmat(t, a, d_in * d_out)
    out = np.zeros((d_in, d_in), dtype=t.ct)
    for i in range(d_in):
        for k in range(d_in):
            out[i, k] = csum(t, [j[i * d_out + aa, k * d_out + aa] for aa in range(d_out)])
    return flat(out)


def _bounds(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    return bounds_of(t, cmat(t, a, ints[0] * ints[1]), *ints)


def _dbounds(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    big = ints[0] * ints[1]
    n = 2 * big * big
    m = (herm(t, a[:n], big) - herm(t, a[n:2 * n], big)).astype(t.ct)
    return bounds_of(t, m, *ints)


def check_trace_one(total: np.floating, name: str) -> None:
    """Raise InvalidInputError(name) when |total - 1| > 2^-12."""
    if abs(float(total) - 1.0) > 2.0**-12:
        raise InvalidInputError(name)


def _wat(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d_in, d_out = ints
    big = d_in * d_out
    n = 2 * big * big
    j = herm(t, a[:n], big)
    sigma = herm(t, a[n:], d_in)
    check_trace_one(rsum(t, [sigma[i, i].real for i in range(d_in)]), "sigma")
    s = psd_sqrt(t, sigma, "sigma")
    t1 = np.zeros((big, big), dtype=t.ct)
    for i in range(d_in):
        for aa in range(d_out):
            for y in range(big):
                t1[i * d_out + aa, y] = csum(t, [t.ct(s[i, k] * j[k * d_out + aa, y])
                                                 for k in range(d_in)])
    m = np.zeros((big, big), dtype=t.ct)
    for x in range(big):
        for k in range(d_in):
            for b in range(d_out):
                m[x, k * d_out + b] = csum(t, [t.ct(t1[x, ll * d_out + b] * s[ll, k])
                                               for ll in range(d_in)])
    return [float(trace_norm_of(t, m))]


def _wprod(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d_in, d_out = ints
    big = d_in * d_out
    n = 2 * big * big
    j = herm(t, a[:n], big)
    phi = cvec(t, a[n:], d_in)
    check_trace_one(rsum(t, [t.real(z.real * z.real + z.imag * z.imag) for z in phi]), "ket")
    x = np.zeros((d_out, d_out), dtype=t.ct)
    for aa in range(d_out):
        for b in range(d_out):
            x[aa, b] = csum(t, [t.ct(t.ct(phi[i] * np.conj(phi[k])) * j[i * d_out + aa,
                                                                         k * d_out + b])
                                for i in range(d_in) for k in range(d_in)])
    return [float(trace_norm_of(t, x))]


def _dphases(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    return [discrim(t, a[0], half_arc_sine(t, a[1:]))]


def _dqubit(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    s = qubit_half_gap(t, cmat(t, a[1:], 2), cmat(t, a[9:], 2))
    return [discrim(t, a[0], s)]


def _twirl(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    n = ints[0]
    d = 2**n
    j = herm(t, a, d * d)
    out = []
    for w in words(n):
        v = pauli_vec(t, w)
        s = csum(t, [t.ct(np.conj(v[x]) * t.ct(j[x, y] * v[y]))
                     for x in range(d * d) for y in range(d * d)])
        out.append(float(t.real(t.real(s.real) / t.real(d * d))))
    return out


def _agf(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    j = herm(t, a, d * d)
    s = rsum(t, [j[i * d + i, k * d + k].real for i in range(d) for k in range(d)])
    f = t.real(s / t.real(d * d))
    return [float(t.real(t.real(t.real(d) * f + 1) / t.real(d + 1)))]


MIRRORS = {
    "hermitian_eigenvalues": _eig,
    "hermitian_eigen": _eig,
    "psd_sqrt": _sqrt,
    "unitary_diamond_from_phases": _uphases,
    "unitary_diamond_qubit": _uqubit,
    "pauli_diagonal_diamond": _pdiag,
    "pauli_channel_diamond": _pchan,
    "qubit_ptm_diamond": _ptm,
    "depolarizing_diamond": _depol,
    "trace_norm": _tnorm,
    "operator_norm": _opnorm,
    "helstrom_success": _helstrom,
    "choi_from_kraus": _choi,
    "choi_of_unitary": _choi_u,
    "choi_output_trace": _ptr,
    "diamond_bounds": _bounds,
    "diamond_distance_bounds": _dbounds,
    "diamond_lower_at": _wat,
    "diamond_lower_product": _wprod,
    "unitary_discrimination_from_phases": _dphases,
    "unitary_discrimination_qubit": _dqubit,
    "pauli_twirl": _twirl,
    "average_gate_fidelity": _agf,
}


def run(name: str, variant: str, ints: list[int], args: list[float], ty: str) -> list[float]:
    """Return the mirror result of one fixture row in the type ty ("f32" or "f64")."""
    t = Ty(ty)
    with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
        return MIRRORS[name](t, ints, args, variant)
