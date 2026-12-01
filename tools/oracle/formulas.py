"""The oracle of ricemath-diamond: routes O, S and X of every function.

Route O: the definition of each quantity in mpmath at 60 digits (mpmath eighe for the
Hermitian eigen decompositions, the closed forms of the unitary and Pauli-diagonal cases,
index sums for the Choi matrices). Route S: an independent mpmath calculation (the general
eigenvalue routine eig, singular values by svd_c, matrix products and Kronecker products in
place of index sums, the Pauli transfer matrix in place of the Choi diagonal, a search over
directions in place of the arc rule, and for the Pauli-diagonal maps the trace norm of the Choi
matrix together with the check that the two Choi bounds meet). Route X: numpy in float64 (a
coarse check). No route calls the code under test.

Each function takes (variant, ints, args) as the fixture row holds them and returns a list of
values (complex values as re, im pairs in row-major order). A route that finds a broken claim
of the theory raises ValueError, and the generator stops.
"""

import itertools
from collections.abc import Callable

import mpmath as mp
import numpy as np

TINY = mp.mpf(10) ** -40
PAULI = {
    "I": ((1, 0), (0, 1)),
    "X": ((0, 1), (1, 0)),
    "Y": ((0, -1j), (1j, 0)),
    "Z": ((1, 0), (0, -1)),
}

Args = list[float]
Vals = list[mp.mpf]
Route = Callable[[str, list[int], Args], Vals]


# ---- mpmath helpers --------------------------------------------------------------------------


def cpairs(args: Args, n: int) -> list[mp.mpc]:
    """Return n complex values from re;im pairs."""
    return [mp.mpc(args[2 * i], args[2 * i + 1]) for i in range(n)]


def mat(args: Args, d: int) -> mp.matrix:
    """Return the d x d complex matrix of the re;im pairs (row-major), as given."""
    z = cpairs(args, d * d)
    m = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            m[i, j] = z[i * d + j]
    return m


def herm(args: Args, d: int) -> mp.matrix:
    """Return the Hermitian matrix of the lower triangle and the real diagonal."""
    m = mat(args, d)
    for i in range(d):
        m[i, i] = mp.mpc(m[i, i].real, 0)
        for j in range(i + 1, d):
            m[i, j] = mp.conj(m[j, i])
    return m


def eye(d: int) -> mp.matrix:
    """Return the identity matrix."""
    return mp.eye(d) * mp.mpc(1, 0)


def adj(m: mp.matrix) -> mp.matrix:
    """Return the conjugate transpose."""
    return m.transpose_conj()


def flat(m: mp.matrix) -> Vals:
    """Return re, im pairs of a matrix (row-major)."""
    out = []
    for i in range(m.rows):
        for j in range(m.cols):
            z = mp.mpc(m[i, j])
            out += [z.real, z.imag]
    return out


def kronm(a: mp.matrix, b: mp.matrix) -> mp.matrix:
    """Return the Kronecker product."""
    out = mp.matrix(a.rows * b.rows, a.cols * b.cols)
    for i in range(a.rows):
        for j in range(a.cols):
            for k in range(b.rows):
                for m in range(b.cols):
                    out[i * b.rows + k, j * b.cols + m] = a[i, j] * b[k, m]
    return out


def unit(d: int, i: int, j: int) -> mp.matrix:
    """Return the matrix unit E_ij."""
    m = mp.matrix(d, d)
    m[i, j] = mp.mpc(1)
    return m


def ket(d: int, i: int) -> mp.matrix:
    """Return the column basis vector |i>."""
    m = mp.matrix(d, 1)
    m[i, 0] = mp.mpc(1)
    return m


def trace(m: mp.matrix) -> mp.mpc:
    """Return the trace."""
    return mp.fsum(m[i, i] for i in range(m.rows))


def eigh(m: mp.matrix) -> tuple[Vals, mp.matrix]:
    """Return the eigenvalues (ascending) and the eigenvectors of a Hermitian matrix."""
    e, q = mp.eighe(m)
    order = sorted(range(m.rows), key=lambda i: e[i])
    vals = [mp.mpf(mp.re(e[i])) for i in order]
    v = mp.matrix(m.rows, m.rows)
    for c, i in enumerate(order):
        for r in range(m.rows):
            v[r, c] = q[r, i]
    return vals, v


def eig_general(m: mp.matrix) -> Vals:
    """Return the real parts of the eigenvalues of the general routine, ascending."""
    e = mp.eig(m, left=False, right=False)
    return sorted(mp.re(z) for z in e)


def clamp(vals: Vals) -> Vals:
    """Return the values with |v| <= 1e-40 max |v| set to 0 (exact zeros of the inputs)."""
    top = max((abs(v) for v in vals), default=mp.mpf(0))
    return [mp.mpf(0) if abs(v) <= TINY * max(top, 1) else v for v in vals]


def psd(vals: Vals) -> Vals:
    """Return the clamped eigenvalues of a PSD matrix (raise for a negative one)."""
    out = clamp(vals)
    if any(v < 0 for v in out):
        msg = "negative eigenvalue"
        raise ValueError(msg)
    return out


def sqrt_psd(m: mp.matrix) -> mp.matrix:
    """Return the PSD square root by the eigen decomposition."""
    vals, v = eigh(m)
    vals = psd(vals)
    d = m.rows
    out = mp.matrix(d, d)
    for k in range(d):
        s = mp.sqrt(vals[k])
        for i in range(d):
            for j in range(d):
                out[i, j] += s * v[i, k] * mp.conj(v[j, k])
    return out


def svd_parts(m: mp.matrix) -> tuple[mp.matrix, Vals, mp.matrix]:
    """Return U, the singular values and V^dagger of m = U diag(s) V^dagger."""
    u, s, vh = mp.svd_c(m)
    return u, [mp.mpf(s[i]) for i in range(s.rows)], vh


def svals(m: mp.matrix) -> Vals:
    """Return the singular values."""
    s = mp.svd_c(m, compute_uv=False)
    return [mp.mpf(s[i]) for i in range(s.rows)]


def tnorm_o(m: mp.matrix) -> mp.mpf:
    """Return the trace norm of a Hermitian matrix: sum |lambda| (eighe)."""
    return mp.fsum(abs(v) for v in eigh(m)[0])


def tnorm_s(m: mp.matrix) -> mp.mpf:
    """Return the trace norm: the sum of the singular values (svd_c)."""
    return mp.fsum(svals(m))


def abs_o(m: mp.matrix) -> mp.matrix:
    """Return |m| of a Hermitian matrix by eighe."""
    vals, v = eigh(m)
    d = m.rows
    out = mp.matrix(d, d)
    for k in range(d):
        for i in range(d):
            for j in range(d):
                out[i, j] += abs(vals[k]) * v[i, k] * mp.conj(v[j, k])
    return out


def abs_s(m: mp.matrix) -> mp.matrix:
    """Return |m| = V diag(s) V^dagger from the singular value decomposition."""
    _, s, vh = svd_parts(m)
    d = m.rows
    return adj(vh) * mp.diag([mp.mpc(x) for x in s]) * vh if d > 1 else mp.matrix([[s[0]]])


def ptrace_out_o(j: mp.matrix, d_in: int, d_out: int) -> mp.matrix:
    """Return Tr_out J by the index sum."""
    out = mp.matrix(d_in, d_in)
    for i in range(d_in):
        for k in range(d_in):
            out[i, k] = mp.fsum(j[i * d_out + a, k * d_out + a] for a in range(d_out))
    return out


def ptrace_out_s(j: mp.matrix, d_in: int, d_out: int) -> mp.matrix:
    """Return Tr_out J = sum_a (I x <a|) J (I x |a>) by matrix products."""
    out = mp.matrix(d_in, d_in)
    for a in range(d_out):
        p = kronm(eye(d_in), ket(d_out, a))
        out += adj(p) * j * p
    return out


def apply_choi(j: mp.matrix, d_in: int, d_out: int, x: mp.matrix) -> mp.matrix:
    """Return Phi(X) = Tr_in[(X^T x I) J] by matrix products."""
    y = kronm(x.T, eye(d_out)) * j
    out = mp.matrix(d_out, d_out)
    for i in range(d_in):
        p = kronm(ket(d_in, i), eye(d_out))
        out += adj(p) * y * p
    return out


def pauli_word(word: str) -> mp.matrix:
    """Return the matrix of a Pauli string (first letter on the most significant qubit)."""
    m = eye(1)
    for ch in word:
        m = kronm(m, mp.matrix(PAULI[ch]))
    return m


def words(n: int) -> list[str]:
    """Return the 4^n Pauli strings in the index order of the crate (I, X, Y, Z per digit)."""
    return ["".join(w) for w in itertools.product("IXYZ", repeat=n)]


def commute(p: str, q: str) -> int:
    """Return +1 when two Pauli strings commute, -1 when they anticommute."""
    anti = sum(1 for a, b in zip(p, q, strict=True) if "I" not in (a, b) and a != b)
    return -1 if anti % 2 else 1


def vecop(m: mp.matrix) -> mp.matrix:
    """Return the column vector v with v[i d_out + a] = M[a, i] (the Choi index order)."""
    d_out, d_in = m.rows, m.cols
    v = mp.matrix(d_in * d_out, 1)
    for i in range(d_in):
        for a in range(d_out):
            v[i * d_out + a, 0] = m[a, i]
    return v


def choi_of_pauli_map(n: int, c: list[mp.mpf]) -> mp.matrix:
    """Return the Choi matrix of X -> sum_P c_P P X P by Kronecker products of E_ij."""
    d = 2**n
    ops = [pauli_word(w) for w in words(n)]
    j = mp.matrix(d * d, d * d)
    for i in range(d):
        for k in range(d):
            e = unit(d, i, k)
            out = mp.matrix(d, d)
            for cp, p in zip(c, ops, strict=True):
                out += cp * p * e * p
            j += kronm(e, out)
    return j


def bounds_o(j: mp.matrix, d_in: int, d_out: int) -> Vals:
    """Return [||J||_1 / d_in, max(lambda_max(Tr_out |J|), lower)] by eighe."""
    lower = tnorm_o(j) / d_in
    r = ptrace_out_o(abs_o(j), d_in, d_out)
    return [lower, max(eigh(r)[0][-1], lower)]


def bounds_s(j: mp.matrix, d_in: int, d_out: int) -> Vals:
    """Return the bounds by singular values, |J| from the SVD and the partial trace by products."""
    lower = tnorm_s(j) / d_in
    r = ptrace_out_s(abs_s(j), d_in, d_out)
    return [lower, max(*svals(r), lower)]


def pauli_check(n: int, c: list[mp.mpf]) -> mp.mpf:
    """Return ||J||_1 / d of a Pauli-diagonal map, and check that the two Choi bounds meet."""
    d = 2**n
    j = choi_of_pauli_map(n, c)
    lo, up = bounds_s(j, d, d)
    if abs(up - lo) > mp.mpf(10) ** -45 * max(1, lo):
        msg = f"Choi bounds of a Pauli-diagonal map differ: {lo} {up}"
        raise ValueError(msg)
    return lo


# ---- seed: eigen -------------------------------------------------------------------------------


def o_eig(_v: str, ints: list[int], a: Args) -> Vals:
    """Eigenvalues by eighe."""
    return eigh(herm(a, ints[0]))[0]


def s_eig(_v: str, ints: list[int], a: Args) -> Vals:
    """Eigenvalues by the general routine eig."""
    return eig_general(herm(a, ints[0]))


def o_sqrt(_v: str, ints: list[int], a: Args) -> Vals:
    """PSD square root by eighe."""
    return flat(sqrt_psd(herm(a, ints[0])))


def s_sqrt(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the root from the SVD (V diag(sqrt s) V^dagger), checked by R R = A."""
    m = herm(a, ints[0])
    d = m.rows
    _, s, vh = svd_parts(m)
    r = adj(vh) * mp.diag([mp.mpc(mp.sqrt(x)) for x in s]) * vh if d > 1 else mp.matrix(
        [[mp.sqrt(s[0])]])
    top = max(1, mp.mnorm(m, 1))
    if mp.mnorm(r * r - m, 1) > mp.mpf(10) ** -50 * top:
        msg = "square root property fails"
        raise ValueError(msg)
    return flat(r)


# ---- seed: unitary -----------------------------------------------------------------------------


def arc_o(phases: list[mp.mpf]) -> mp.mpf:
    """Return s = sin(a / 2) of the shortest arc a that holds the phases, or 1 (the arc rule)."""
    tau = 2 * mp.pi
    x = sorted(mp.fmod(mp.fmod(p, tau) + tau, tau) for p in phases)
    n = len(x)
    gaps = [(x[0] + tau - x[-1], n - 1)] + [(x[k + 1] - x[k], k) for k in range(n - 1)]
    _, at = max(gaps, key=lambda g: g[0])
    a = x[-1] - x[0] if at == n - 1 else x[at] + tau - x[at + 1]
    return mp.mpf(1) if a >= mp.pi else mp.sin(a / 2)


def arc_s(phases: list[mp.mpf]) -> mp.mpf:
    """Return sqrt(1 - delta^2) with delta = max(0, max_phi min_k cos(theta_k - phi)).

    The best direction phi is a phase or the middle of two phases (either side): a search over
    these directions, with no sorting and no gaps.
    """
    cands = list(phases)
    for p, q in itertools.combinations(phases, 2):
        cands += [(p + q) / 2, (p + q) / 2 + mp.pi]
    delta = max(min(mp.cos(t - phi) for t in phases) for phi in cands)
    delta = max(delta, mp.mpf(0))
    return mp.sqrt(1 - delta * delta)


def qubit_gap_o(u: mp.matrix, v: mp.matrix) -> mp.mpf:
    """Return min(1, sqrt(|(w00 - w11)^2 + 4 w01 w10|) / 2) for W = U^dagger V."""
    w = adj(u) * v
    z = (w[0, 0] - w[1, 1]) ** 2 + 4 * w[0, 1] * w[1, 0]
    return min(mp.mpf(1), mp.sqrt(abs(z)) / 2)


def qubit_gap_s(u: mp.matrix, v: mp.matrix) -> mp.mpf:
    """Return min(1, |lambda_1 - lambda_2| / 2) by the general eigenvalue routine."""
    e = mp.eig(adj(u) * v, left=False, right=False)
    return min(mp.mpf(1), abs(e[0] - e[1]) / 2)


def two_unitaries(a: Args) -> tuple[mp.matrix, mp.matrix]:
    """Return the qubit unitaries u and v of 16 args."""
    return mat(a[:8], 2), mat(a[8:16], 2)


def o_uphases(_v: str, _i: list[int], a: Args) -> Vals:
    """2 sin(a / 2) by the arc rule."""
    return [2 * arc_o([mp.mpf(x) for x in a])]


def s_uphases(_v: str, _i: list[int], a: Args) -> Vals:
    """2 sqrt(1 - delta^2) by the search over directions."""
    return [2 * arc_s([mp.mpf(x) for x in a])]


def o_uqubit(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the closed form of the two eigenvalues."""
    return [2 * qubit_gap_o(*two_unitaries(a))]


def s_uqubit(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the eigenvalues of W by mpmath eig."""
    return [2 * qubit_gap_s(*two_unitaries(a))]


# ---- pauli -------------------------------------------------------------------------------------


def o_pdiag(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum |c_P|."""
    del ints
    return [mp.fsum(abs(mp.mpf(x)) for x in a)]


def s_pdiag(_v: str, ints: list[int], a: Args) -> Vals:
    """||J||_1 / d of the map (n <= 2) with the check that the bounds meet; else a reverse sum."""
    c = [mp.mpf(x) for x in a]
    if ints[0] <= 2:
        return [pauli_check(ints[0], c)]
    return [mp.fsum(abs(x) for x in reversed(c))]


def pq(ints: list[int], a: Args) -> list[mp.mpf]:
    """Return p - q of the args p (4^n values) then q."""
    m = 4 ** ints[0]
    return [mp.mpf(x) - mp.mpf(y) for x, y in zip(a[:m], a[m:2 * m], strict=True)]


def o_pchan(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum |p_P - q_P|."""
    return [mp.fsum(abs(x) for x in pq(ints, a))]


def s_pchan(_v: str, ints: list[int], a: Args) -> Vals:
    """As s_pdiag for c = p - q."""
    c = pq(ints, a)
    if ints[0] <= 2:
        return [pauli_check(ints[0], c)]
    return [mp.fsum(abs(x) for x in reversed(c))]


def o_ptm(_v: str, _i: list[int], a: Args) -> Vals:
    """(|x + y + z| + |x - y - z| + |y - x - z| + |z - x - y|) / 4 of the differences."""
    x, y, z = (mp.mpf(a[k]) - mp.mpf(a[3 + k]) for k in range(3))
    return [(abs(x + y + z) + abs(x - y - z) + abs(y - x - z) + abs(z - x - y)) / 4]


def s_ptm(_v: str, _i: list[int], a: Args) -> Vals:
    """||J||_1 / 2 of X -> 1/2 sum_Q dlambda_Q Tr(Q X) Q (the PTM definition), bounds checked."""
    lam = {"I": mp.mpf(0)}
    for k, q in enumerate("XYZ"):
        lam[q] = mp.mpf(a[k]) - mp.mpf(a[3 + k])
    j = mp.matrix(4, 4)
    for i in range(2):
        for k in range(2):
            e = unit(2, i, k)
            out = mp.matrix(2, 2)
            for q in "IXYZ":
                qm = pauli_word(q)
                out += lam[q] * trace(qm * e) * qm / 2
            j += kronm(e, out)
    lo, up = bounds_s(j, 2, 2)
    if abs(up - lo) > mp.mpf(10) ** -45 * max(1, lo):
        msg = "PTM bounds differ"
        raise ValueError(msg)
    return [lo]


def o_depol(_v: str, ints: list[int], a: Args) -> Vals:
    """2 |p - q| (d^2 - 1) / d^2."""
    d = ints[0]
    return [2 * abs(mp.mpf(a[0]) - mp.mpf(a[1])) * (d * d - 1) / mp.mpf(d * d)]


def s_depol(_v: str, ints: list[int], a: Args) -> Vals:
    """||J_p - J_q||_1 / d of the Choi matrices (d <= 4); else the eigenvalue count."""
    d, p, q = ints[0], mp.mpf(a[0]), mp.mpf(a[1])
    if d > 4:
        g = abs(p - q)
        return [(g * abs(d - mp.mpf(1) / d) + (d * d - 1) * g / d) / d]
    omega = mp.matrix(d * d, 1)
    for i in range(d):
        omega[i * d + i, 0] = 1
    big = omega * adj(omega)
    j = (q - p) * big + (p - q) * eye(d * d) / d
    return [tnorm_s(j) / d]


# ---- norms -------------------------------------------------------------------------------------


def o_tnorm(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum |lambda| by eighe."""
    return [tnorm_o(herm(a, ints[0]))]


def s_tnorm(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum of the singular values."""
    return [tnorm_s(herm(a, ints[0]))]


def o_opnorm(_v: str, ints: list[int], a: Args) -> Vals:
    """Max |lambda| by eighe."""
    return [max(abs(v) for v in eigh(herm(a, ints[0]))[0])]


def s_opnorm(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the largest singular value."""
    return [max(svals(herm(a, ints[0])))]


def helstrom_m(ints: list[int], a: Args) -> mp.matrix:
    """Return prior rho - (1 - prior) sigma."""
    d = ints[0]
    w = mp.mpf(a[0])
    rho = herm(a[1:], d)
    sigma = herm(a[1 + 2 * d * d:], d)
    return w * rho - (1 - w) * sigma


def o_helstrom(_v: str, ints: list[int], a: Args) -> Vals:
    """(1 + ||M||_1) / 2 by eighe."""
    return [(1 + tnorm_o(helstrom_m(ints, a))) / 2]


def s_helstrom(_v: str, ints: list[int], a: Args) -> Vals:
    """(1 + ||M||_1) / 2 by singular values."""
    return [(1 + tnorm_s(helstrom_m(ints, a))) / 2]


# ---- choi --------------------------------------------------------------------------------------


def kraus_ops(a: Args, d_in: int, d_out: int) -> list[mp.matrix]:
    """Return the d_out x d_in Kraus operators of the args."""
    n = d_in * d_out
    count = len(a) // (2 * n)
    out = []
    for m in range(count):
        z = cpairs(a[2 * n * m:], n)
        k = mp.matrix(d_out, d_in)
        for r in range(d_out):
            for c in range(d_in):
                k[r, c] = z[r * d_in + c]
        out.append(k)
    return out


def choi_index(ks: list[mp.matrix], d_in: int, d_out: int) -> mp.matrix:
    """Return J[(i d_out + a), (j d_out + b)] = sum_m K_m[a, i] conj(K_m[b, j])."""
    big = d_in * d_out
    j = mp.matrix(big, big)
    for i in range(d_in):
        for a in range(d_out):
            for jj in range(d_in):
                for b in range(d_out):
                    j[i * d_out + a, jj * d_out + b] = mp.fsum(
                        k[a, i] * mp.conj(k[b, jj]) for k in ks)
    return j


def choi_products(ks: list[mp.matrix], d_in: int, d_out: int) -> mp.matrix:
    """Return J = sum_ij E_ij x Phi(E_ij) by matrix and Kronecker products."""
    big = d_in * d_out
    j = mp.matrix(big, big)
    for i in range(d_in):
        for k in range(d_in):
            e = unit(d_in, i, k)
            out = mp.matrix(d_out, d_out)
            for op in ks:
                out += op * e * adj(op)
            j += kronm(e, out)
    return j


def o_choi(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the index formula."""
    return flat(choi_index(kraus_ops(a, *ints), *ints))


def s_choi(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum of E_ij x Phi(E_ij)."""
    return flat(choi_products(kraus_ops(a, *ints), *ints))


def o_choi_u(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the index formula with one Kraus operator U."""
    d = ints[0]
    return flat(choi_index([mat(a, d)], d, d))


def s_choi_u(_v: str, ints: list[int], a: Args) -> Vals:
    """(I x U) |Omega><Omega| (I x U^dagger)."""
    d = ints[0]
    omega = mp.matrix(d * d, 1)
    for i in range(d):
        omega[i * d + i, 0] = 1
    big = kronm(eye(d), mat(a, d))
    return flat(big * omega * adj(omega) * adj(big))


def o_ptr(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the index sum (the matrix as given, not its Hermitian part)."""
    d_in, d_out = ints
    return flat(ptrace_out_o(mat(a, d_in * d_out), d_in, d_out))


def s_ptr(_v: str, ints: list[int], a: Args) -> Vals:
    """Sum of (I x <a|) J (I x |a>)."""
    d_in, d_out = ints
    return flat(ptrace_out_s(mat(a, d_in * d_out), d_in, d_out))


# ---- bounds and witness ------------------------------------------------------------------------


def one_j(ints: list[int], a: Args) -> mp.matrix:
    """Return the Hermitian J of the args."""
    return herm(a, ints[0] * ints[1])


def two_j(ints: list[int], a: Args) -> mp.matrix:
    """Return J1 - J2 of the args."""
    n = 2 * (ints[0] * ints[1]) ** 2
    return herm(a[:n], ints[0] * ints[1]) - herm(a[n:2 * n], ints[0] * ints[1])


def o_bounds(_v: str, ints: list[int], a: Args) -> Vals:
    """Bounds by eighe."""
    return bounds_o(one_j(ints, a), *ints)


def s_bounds(_v: str, ints: list[int], a: Args) -> Vals:
    """Bounds by singular values."""
    return bounds_s(one_j(ints, a), *ints)


def o_dbounds(_v: str, ints: list[int], a: Args) -> Vals:
    """Bounds of J1 - J2 by eighe."""
    return bounds_o(two_j(ints, a), *ints)


def s_dbounds(_v: str, ints: list[int], a: Args) -> Vals:
    """Bounds of J1 - J2 by singular values."""
    return bounds_s(two_j(ints, a), *ints)


def witness_parts(ints: list[int], a: Args) -> tuple[mp.matrix, mp.matrix]:
    """Return J and the second argument (sigma, or the ket as a column)."""
    d_in, d_out = ints
    n = 2 * (d_in * d_out) ** 2
    j = herm(a[:n], d_in * d_out)
    rest = a[n:]
    if len(rest) == 2 * d_in:
        k = mp.matrix(d_in, 1)
        for i, z in enumerate(cpairs(rest, d_in)):
            k[i, 0] = z
        return j, k
    return j, herm(rest, d_in)


def o_wat(_v: str, ints: list[int], a: Args) -> Vals:
    """||(S x I) J (S x I)||_1, S = sqrt(sigma) by eighe, the product by index sums."""
    d_in, d_out = ints
    j, sigma = witness_parts(ints, a)
    s = sqrt_psd(sigma)
    big = d_in * d_out
    m = mp.matrix(big, big)
    for i in range(d_in):
        for aa in range(d_out):
            for jj in range(d_in):
                for b in range(d_out):
                    m[i * d_out + aa, jj * d_out + b] = mp.fsum(
                        s[i, k] * j[k * d_out + aa, ll * d_out + b] * s[ll, jj]
                        for k in range(d_in) for ll in range(d_in))
    return [tnorm_o(m)]


def o_wprod(_v: str, ints: list[int], a: Args) -> Vals:
    """||X||_1 with X_ab = sum_ij phi_i conj(phi_j) J[(i, a), (j, b)] (eighe)."""
    d_in, d_out = ints
    j, phi = witness_parts(ints, a)
    x = mp.matrix(d_out, d_out)
    for aa in range(d_out):
        for b in range(d_out):
            x[aa, b] = mp.fsum(phi[i, 0] * mp.conj(phi[k, 0]) * j[i * d_out + aa, k * d_out + b]
                               for i in range(d_in) for k in range(d_in))
    return [tnorm_o(x)]


def s_wat(_v: str, ints: list[int], a: Args) -> Vals:
    """Return the root from the SVD of sigma, Kronecker products, singular values."""
    d_in, d_out = ints
    j, sigma = witness_parts(ints, a)
    _, s, vh = svd_parts(sigma)
    root = adj(vh) * mp.diag([mp.mpc(mp.sqrt(x)) for x in s]) * vh if d_in > 1 else mp.matrix(
        [[mp.sqrt(s[0])]])
    big = kronm(root, eye(d_out))
    return [tnorm_s(big * j * big)]


def s_wprod(_v: str, ints: list[int], a: Args) -> Vals:
    """Phi(|phi><phi|) by Tr_in[(X^T x I) J] with products, then singular values."""
    d_in, d_out = ints
    j, phi = witness_parts(ints, a)
    return [tnorm_s(apply_choi(j, d_in, d_out, phi * adj(phi)))]


# ---- discrim -----------------------------------------------------------------------------------


def discrim(prior: mp.mpf, s: mp.mpf) -> mp.mpf:
    """Return min(1, (1 + sqrt((1 - 2 w)^2 + 4 w (1 - w) s^2)) / 2)."""
    w = prior
    return min(mp.mpf(1), (1 + mp.sqrt((1 - 2 * w) ** 2 + 4 * w * (1 - w) * s * s)) / 2)


def discrim_s(prior: mp.mpf, s: mp.mpf) -> mp.mpf:
    """Return (1 + ||w |a><a| - (1 - w) |b><b|||_1) / 2 for two unit vectors with |<a|b>|^2 =.

    1 - s^2 (singular values of the 2 x 2 matrix).
    """
    c = mp.sqrt(1 - s * s)
    a = mp.matrix([[1], [0]])
    b = mp.matrix([[c], [s]])
    m = prior * a * adj(a) - (1 - prior) * b * adj(b)
    return min(mp.mpf(1), (1 + tnorm_s(m)) / 2)


def o_dphases(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the arc rule."""
    return [discrim(mp.mpf(a[0]), arc_o([mp.mpf(x) for x in a[1:]]))]


def s_dphases(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the search over directions and two vectors."""
    return [discrim_s(mp.mpf(a[0]), arc_s([mp.mpf(x) for x in a[1:]]))]


def o_dqubit(_v: str, _i: list[int], a: Args) -> Vals:
    """Return the closed form of the two eigenvalues."""
    return [discrim(mp.mpf(a[0]), qubit_gap_o(*two_unitaries(a[1:])))]


def s_dqubit(_v: str, _i: list[int], a: Args) -> Vals:
    """Mpmath eig and two vectors."""
    return [discrim_s(mp.mpf(a[0]), qubit_gap_s(*two_unitaries(a[1:])))]


# ---- twirl -------------------------------------------------------------------------------------


def o_twirl(_v: str, ints: list[int], a: Args) -> Vals:
    """p_P = Re <<P|J|P>> / d^2 by index sums."""
    n = ints[0]
    d = 2**n
    j = herm(a, d * d)
    out = []
    for w in words(n):
        v = vecop(pauli_word(w))
        s = mp.fsum(mp.conj(v[x, 0]) * j[x, y] * v[y, 0] for x in range(d * d)
                    for y in range(d * d))
        out.append(mp.re(s) / (d * d))
    return out


def ptm_diag(j: mp.matrix, d: int, ops: list[mp.matrix]) -> list[mp.mpf]:
    """Return Re Tr(Q Phi(Q)) / d for the operators Q (Phi from J by products)."""
    return [mp.re(trace(adj(q) * apply_choi(j, d, d, q))) / d for q in ops]


def s_twirl(_v: str, ints: list[int], a: Args) -> Vals:
    """p_P = sum_Q chi(P, Q) R_QQ / d^2 from the diagonal of the Pauli transfer matrix."""
    n = ints[0]
    d = 2**n
    ws = words(n)
    r = ptm_diag(herm(a, d * d), d, [pauli_word(w) for w in ws])
    return [mp.fsum(commute(p, q) * rq for q, rq in zip(ws, r, strict=True)) / (d * d)
            for p in ws]


def o_agf(_v: str, ints: list[int], a: Args) -> Vals:
    """(d F_pro + 1) / (d + 1), F_pro = sum_ij Re J[(i, i), (j, j)] / d^2."""
    d = ints[0]
    j = herm(a, d * d)
    f = mp.fsum(mp.re(j[i * d + i, k * d + k]) for i in range(d) for k in range(d)) / (d * d)
    return [(d * f + 1) / (d + 1)]


def s_agf(_v: str, ints: list[int], a: Args) -> Vals:
    """F_pro = sum_W Re Tr(W^dagger Phi(W)) / d^3 over the d^2 clock and shift operators."""
    d = ints[0]
    j = herm(a, d * d)
    shift = mp.matrix(d, d)
    clock = mp.matrix(d, d)
    for i in range(d):
        shift[(i + 1) % d, i] = 1
        clock[i, i] = mp.expjpi(mp.mpf(2 * i) / d)
    ops = [shift**x * clock**z for x in range(d) for z in range(d)]
    f = mp.fsum(r * d for r in ptm_diag(j, d, ops)) / d**3
    return [(d * f + 1) / (d + 1)]


# ---- route X (numpy float64) -------------------------------------------------------------------


def nmat(a: Args, d: int) -> np.ndarray:
    """Return a complex numpy matrix of re;im pairs."""
    x = np.array(a[: 2 * d * d], dtype=np.float64)
    return (x[0::2] + 1j * x[1::2]).reshape(d, d)


def nherm(a: Args, d: int) -> np.ndarray:
    """Return the Hermitian matrix of the lower triangle."""
    m = nmat(a, d)
    low = np.tril(m, -1)
    return low + low.conj().T + np.diag(m.diagonal().real)


def nflat(z: np.ndarray) -> list[float]:
    """Return re;im pairs."""
    return [float(w) for v in np.asarray(z).reshape(-1) for w in (v.real, v.imag)]


def ntn(m: np.ndarray) -> float:
    """Return the trace norm by numpy svd."""
    return float(np.sum(np.linalg.svd(m, compute_uv=False)))


def nbounds(j: np.ndarray, d_in: int, d_out: int) -> list[float]:
    """Return the bounds by numpy eigh."""
    w, v = np.linalg.eigh(j)
    absj = (v * np.abs(w)) @ v.conj().T
    r = np.einsum("iaja->ij", absj.reshape(d_in, d_out, d_in, d_out))
    lo = float(np.sum(np.abs(w))) / d_in
    return [lo, max(float(np.linalg.eigvalsh(r)[-1]), lo)]


def x_eig(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigvalsh."""
    return [float(v) for v in np.linalg.eigvalsh(nherm(a, i[0]))]


def x_sqrt(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigh with clipped eigenvalues."""
    w, v = np.linalg.eigh(nherm(a, i[0]))
    return nflat((v * np.sqrt(np.clip(w, 0, None))) @ v.conj().T)


def x_uphases(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy: the eigenvalues e^(i theta) and the arc of the largest angular gap."""
    x = np.sort(np.mod(np.array(a), 2 * np.pi))
    gaps = np.diff(np.concatenate([x, [x[0] + 2 * np.pi]]))
    arc = 2 * np.pi - np.max(gaps)
    return [2.0 if arc >= np.pi else float(2 * np.sin(arc / 2))]


def x_uqubit(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy eigvals of U^dagger V."""
    w = np.linalg.eigvals(nmat(a[:8], 2).conj().T @ nmat(a[8:16], 2))
    return [min(2.0, float(abs(w[0] - w[1])))]


def x_pdiag(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy sum of abs."""
    return [float(np.sum(np.abs(np.array(a))))]


def x_pchan(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy l1 distance."""
    m = 4 ** i[0]
    return [float(np.sum(np.abs(np.array(a[:m]) - np.array(a[m:2 * m]))))]


def x_ptm(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy Walsh-Hadamard transform of the differences."""
    dl = np.array([0.0, *(np.array(a[:3]) - np.array(a[3:6]))])
    h = np.array([[1, 1, 1, 1], [1, 1, -1, -1], [1, -1, 1, -1], [1, -1, -1, 1]])
    return [float(np.sum(np.abs(h @ dl)) / 4)]


def x_depol(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy closed form."""
    d = i[0]
    return [float(2 * abs(a[0] - a[1]) * (1 - 1 / d**2))]


def x_tnorm(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy svd."""
    return [ntn(nherm(a, i[0]))]


def x_opnorm(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy matrix 2-norm."""
    return [float(np.linalg.norm(nherm(a, i[0]), 2))]


def x_helstrom(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy svd."""
    d, w = i[0], a[0]
    m = w * nherm(a[1:], d) - (1 - w) * nherm(a[1 + 2 * d * d:], d)
    return [(1 + ntn(m)) / 2]


def x_choi(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy einsum over the Kraus operators."""
    d_in, d_out = i
    n = d_in * d_out
    ks = np.array(a, dtype=np.float64)
    ks = (ks[0::2] + 1j * ks[1::2]).reshape(-1, d_out, d_in)
    j = np.einsum("mai,mbj->iajb", ks, ks.conj()).reshape(n, n)
    return nflat(j)


def x_choi_u(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy outer product of vec(U)."""
    d = i[0]
    v = nmat(a, d).T.reshape(-1)
    return nflat(np.outer(v, v.conj()))


def x_ptr(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy einsum."""
    d_in, d_out = i
    return nflat(np.einsum("iaja->ij", nmat(a, d_in * d_out).reshape(d_in, d_out, d_in, d_out)))


def x_bounds(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigh."""
    return nbounds(nherm(a, i[0] * i[1]), *i)


def x_dbounds(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigh of the difference."""
    big = i[0] * i[1]
    n = 2 * big * big
    return nbounds(nherm(a[:n], big) - nherm(a[n:2 * n], big), *i)


def x_wat(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy eigh for the root, kron, svd."""
    d_in, d_out = i
    big = d_in * d_out
    n = 2 * big * big
    w, v = np.linalg.eigh(nherm(a[n:], d_in))
    root = (v * np.sqrt(np.clip(w, 0, None))) @ v.conj().T
    k = np.kron(root, np.eye(d_out))
    return [ntn(k @ nherm(a[:n], big) @ k)]


def x_wprod(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy einsum, svd."""
    d_in, d_out = i
    big = d_in * d_out
    n = 2 * big * big
    j = nherm(a[:n], big).reshape(d_in, d_out, d_in, d_out)
    r = np.array(a[n:])
    phi = r[0::2] + 1j * r[1::2]
    x = np.einsum("i,j,iajb->ab", phi, phi.conj(), j)
    return [ntn(x)]


def x_dphases(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy closed form with the numpy arc."""
    s = x_uphases("-", [], a[1:])[0] / 2
    w = a[0]
    return [min(1.0, (1 + float(np.sqrt((1 - 2 * w) ** 2 + 4 * w * (1 - w) * s * s))) / 2)]


def x_dqubit(_v: str, _i: list[int], a: Args) -> list[float]:
    """Numpy eigvals."""
    s = x_uqubit("-", [], a[1:])[0] / 2
    w = a[0]
    return [min(1.0, (1 + float(np.sqrt((1 - 2 * w) ** 2 + 4 * w * (1 - w) * s * s))) / 2)]


def x_twirl(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy vec(P)^dagger J vec(P) / d^2."""
    n = i[0]
    d = 2**n
    j = nherm(a, d * d)
    out = []
    for w in words(n):
        p = np.array([[1.0 + 0j]])
        for ch in w:
            p = np.kron(p, np.array(PAULI[ch], dtype=complex))
        v = p.T.reshape(-1)
        out.append(float((v.conj() @ j @ v).real) / d**2)
    return out


def x_agf(_v: str, i: list[int], a: Args) -> list[float]:
    """Numpy vec(I)^dagger J vec(I)."""
    d = i[0]
    v = np.eye(d).reshape(-1)
    f = float((v @ nherm(a, d * d) @ v).real) / d**2
    return [(d * f + 1) / (d + 1)]


ROUTES: dict[str, tuple[Route, Route]] = {
    "hermitian_eigenvalues": (o_eig, s_eig),
    "hermitian_eigen": (o_eig, s_eig),
    "psd_sqrt": (o_sqrt, s_sqrt),
    "unitary_diamond_from_phases": (o_uphases, s_uphases),
    "unitary_diamond_qubit": (o_uqubit, s_uqubit),
    "pauli_diagonal_diamond": (o_pdiag, s_pdiag),
    "pauli_channel_diamond": (o_pchan, s_pchan),
    "qubit_ptm_diamond": (o_ptm, s_ptm),
    "depolarizing_diamond": (o_depol, s_depol),
    "trace_norm": (o_tnorm, s_tnorm),
    "operator_norm": (o_opnorm, s_opnorm),
    "helstrom_success": (o_helstrom, s_helstrom),
    "choi_from_kraus": (o_choi, s_choi),
    "choi_of_unitary": (o_choi_u, s_choi_u),
    "choi_output_trace": (o_ptr, s_ptr),
    "diamond_bounds": (o_bounds, s_bounds),
    "diamond_distance_bounds": (o_dbounds, s_dbounds),
    "diamond_lower_at": (o_wat, s_wat),
    "diamond_lower_product": (o_wprod, s_wprod),
    "unitary_discrimination_from_phases": (o_dphases, s_dphases),
    "unitary_discrimination_qubit": (o_dqubit, s_dqubit),
    "pauli_twirl": (o_twirl, s_twirl),
    "average_gate_fidelity": (o_agf, s_agf),
}

XROUTES: dict[str, Callable[[str, list[int], Args], list[float]]] = {
    "hermitian_eigenvalues": x_eig,
    "hermitian_eigen": x_eig,
    "psd_sqrt": x_sqrt,
    "unitary_diamond_from_phases": x_uphases,
    "unitary_diamond_qubit": x_uqubit,
    "pauli_diagonal_diamond": x_pdiag,
    "pauli_channel_diamond": x_pchan,
    "qubit_ptm_diamond": x_ptm,
    "depolarizing_diamond": x_depol,
    "trace_norm": x_tnorm,
    "operator_norm": x_opnorm,
    "helstrom_success": x_helstrom,
    "choi_from_kraus": x_choi,
    "choi_of_unitary": x_choi_u,
    "choi_output_trace": x_ptr,
    "diamond_bounds": x_bounds,
    "diamond_distance_bounds": x_dbounds,
    "diamond_lower_at": x_wat,
    "diamond_lower_product": x_wprod,
    "unitary_discrimination_from_phases": x_dphases,
    "unitary_discrimination_qubit": x_dqubit,
    "pauli_twirl": x_twirl,
    "average_gate_fidelity": x_agf,
}
