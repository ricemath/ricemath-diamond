import { DiamondError } from "../../wasm/js/diamond.js";
import { call, column, dimension, engine } from "./engine.ts";

/**
 * Construct the dimensionless Choi matrix from Kraus operators.
 * @customfunction CHOI_FROM_KRAUS
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param kraus Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries;
 * row-major range with interleaved real and imaginary numbers.
 * @returns Dimensionless Choi entries as an interleaved real/imaginary column, input first.
 */
export function choi_from_kraus(d_in: number, d_out: number, kraus: number[][]): number[][] {
  return call(() =>
    column(engine().f64.choiFromKraus(dimension("d_in", d_in), dimension("d_out", d_out), kraus)),
  );
}

/**
 * Construct the dimensionless Choi matrix of a unitary channel.
 * @customfunction CHOI_OF_UNITARY
 * @param d Dimension, integer 1..16 with d*d at most 16.
 * @param u Dimensionless finite unitary d*d complex entries, row-major range;
 * interleaved real and imaginary numbers, unitarity tolerance 2^-12.
 * @returns Dimensionless Choi entries as an interleaved real/imaginary column, input first.
 */
export function choi_of_unitary(d: number, u: number[][]): number[][] {
  return call(() => column(engine().f64.choiOfUnitary(dimension("d", d), u)));
}

/**
 * Trace out the output of a dimensionless Choi matrix.
 * @customfunction CHOI_OUTPUT_TRACE
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param j Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range;
 * interleaved real and imaginary numbers, Hermiticity not required.
 * @returns Dimensionless d_in*d_in partial trace as an interleaved real/imaginary column.
 */
export function choi_output_trace(d_in: number, d_out: number, j: number[][]): number[][] {
  return call(() =>
    column(engine().f64.choiOutputTrace(dimension("d_in", d_in), dimension("d_out", d_out), j)),
  );
}

/**
 * Return the ascending eigenvalues of a Hermitian matrix.
 * @customfunction HERMITIAN_EIGENVALUES
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary
 * numbers; only the lower triangle and real diagonal are used after validation.
 * @returns Ascending eigenvalues as a column, in the units of a; negative values retained.
 */
export function hermitian_eigenvalues(d: number, a: number[][]): number[][] {
  return call(() => column(engine().f64.hermitianEigenvalues(dimension("d", d), a)));
}

function integer(name: string, value: number, max: number): number {
  dimension(name, value);
  if (value > max) throw new DiamondError(1, name, `must be an integer in 1..${String(max)}`);
  return value;
}

/** Compute Hermitian eigenvalues and eigenvectors.
 * @customfunction HERMITIAN_EIGEN
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.
 * @returns Column: d ascending values in units of a, then dimensionless row-major interleaved vectors.
 */
export function hermitian_eigen(d: number, a: number[][]): number[][] {
  return call(() => column(engine().f64.hermitianEigen(dimension("d", d), a)));
}

/** Compute a positive semidefinite matrix square root.
 * @customfunction PSD_SQRT
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max|lambda| fail.
 * @returns Interleaved complex column in square-root units of a.
 */
export function psd_sqrt(d: number, a: number[][]): number[][] {
  return call(() => column(engine().f64.psdSqrt(dimension("d", d), a)));
}

/** Bound the diamond norm of a Hermiticity-preserving map.
 * @customfunction DIAMOND_BOUNDS
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param j Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range.
 * @returns Dimensionless one-row array [lower, upper].
 */
export function diamond_bounds(d_in: number, d_out: number, j: number[][]): number[][] {
  return call(() => {
    const b = engine().f64.diamondBounds(dimension("d_in", d_in), dimension("d_out", d_out), j);
    return [[b.lower, b.upper]];
  });
}

/** Bound the diamond distance between two maps.
 * @customfunction DIAMOND_DISTANCE_BOUNDS
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param j1 Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range.
 * @param j2 Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range.
 * @returns Dimensionless one-row array [lower, upper].
 */
export function diamond_distance_bounds(
  d_in: number,
  d_out: number,
  j1: number[][],
  j2: number[][],
): number[][] {
  return call(() => {
    const b = engine().f64.diamondDistanceBounds(
      dimension("d_in", d_in),
      dimension("d_out", d_out),
      j1.flat().length / 2,
      j1,
      j2,
    );
    return [[b.lower, b.upper]];
  });
}

/** Sum the absolute Hermitian eigenvalues.
 * @customfunction TRACE_NORM
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.
 * @returns Nonnegative norm in units of a.
 */
export function trace_norm(d: number, a: number[][]): number {
  return call(() => engine().f64.traceNorm(dimension("d", d), a));
}

/** Return the largest absolute Hermitian eigenvalue.
 * @customfunction OPERATOR_NORM
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.
 * @returns Nonnegative norm in units of a.
 */
export function operator_norm(d: number, a: number[][]): number {
  return call(() => engine().f64.operatorNorm(dimension("d", d), a));
}

/** Compute optimal binary state discrimination success.
 * @customfunction HELSTROM_SUCCESS
 * @param d Dimension, integer 1..16.
 * @param prior Dimensionless prior for rho, finite in [0,1].
 * @param rho Finite Hermitian d*d dimensionless complex entries, row-major interleaved range.
 * @param sigma Finite Hermitian d*d dimensionless complex entries, row-major interleaved range.
 * @returns Dimensionless success probability; state normalization and positivity are assumed.
 */
export function helstrom_success(
  d: number,
  prior: number,
  rho: number[][],
  sigma: number[][],
): number {
  return call(() =>
    engine().f64.helstromSuccess(dimension("d", d), prior, rho.flat().length / 2, rho, sigma),
  );
}

/** Compute the Schatten p-norm of a Hermitian matrix.
 * @customfunction SCHATTEN_NORM
 * @param d Dimension, integer 1..16.
 * @param a Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.
 * @param p Dimensionless exponent, finite and at least 1.
 * @returns Nonnegative norm in units of a.
 */
export function schatten_norm(d: number, a: number[][], p: number): number {
  return call(() => engine().f64.schattenNorm(dimension("d", d), p, a));
}

/** Compute squared fidelity between density matrices.
 * @customfunction STATE_FIDELITY
 * @param d Dimension, integer 1..16.
 * @param rho Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1.
 * @param sigma Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1.
 * @returns Dimensionless squared fidelity in [0,1] up to rounding, without clamping.
 */
export function state_fidelity(d: number, rho: number[][], sigma: number[][]): number {
  return call(() =>
    engine().f64.stateFidelity(dimension("d", d), rho.flat().length / 2, rho, sigma),
  );
}

/** Compute the exact diamond norm of a Pauli-diagonal map.
 * @customfunction PAULI_DIAGONAL_DIAMOND
 * @param n Qubit count, integer 1..4.
 * @param c 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant.
 * @returns Dimensionless diamond norm.
 */
export function pauli_diagonal_diamond(n: number, c: number[][]): number {
  return call(() => engine().f64.pauliDiagonalDiamond(integer("n", n, 4), c));
}

/** Compute exact diamond distance between Pauli channels.
 * @customfunction PAULI_CHANNEL_DIAMOND
 * @param n Qubit count, integer 1..4.
 * @param p 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant.
 * @param q 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p.
 * @returns Full dimensionless diamond distance.
 */
export function pauli_channel_diamond(n: number, p: number[][], q: number[][]): number {
  return call(() => engine().f64.pauliChannelDiamond(integer("n", n, 4), p.flat().length, p, q));
}

/** Compute exact distance from qubit Pauli transfer diagonals.
 * @customfunction QUBIT_PTM_DIAMOND
 * @param a Three finite dimensionless values in X,Y,Z order; positivity is not checked.
 * @param b Three finite dimensionless values in X,Y,Z order; positivity is not checked.
 * @returns Full dimensionless diamond distance.
 */
export function qubit_ptm_diamond(a: number[][], b: number[][]): number {
  return call(() => engine().f64.qubitPtmDiamond(a.flat().length, a, b));
}

/** Compute exact distance of depolarizing maps toward I/d.
 * @customfunction DEPOLARIZING_DIAMOND
 * @param d Dimension, integer 1..16.
 * @param p Finite dimensionless mixing weight; signed values accepted.
 * @param q Finite dimensionless mixing weight; signed values accepted.
 * @returns Full dimensionless diamond distance.
 */
export function depolarizing_diamond(d: number, p: number, q: number): number {
  return call(() => engine().f64.depolarizingDiamond(dimension("d", d), p, q));
}

/** Compute exact distance of maps mixing toward diag(rho).
 * @customfunction DEPHASING_DIAMOND
 * @param d Dimension, integer 1..16.
 * @param p Finite dimensionless mixing weight; signed values accepted.
 * @param q Finite dimensionless mixing weight; signed values accepted.
 * @returns Full dimensionless diamond distance.
 */
export function dephasing_diamond(d: number, p: number, q: number): number {
  return call(() => engine().f64.dephasingDiamond(dimension("d", d), p, q));
}

/** Compute exact distance between Weyl channels.
 * @customfunction WEYL_CHANNEL_DIAMOND
 * @param d Dimension, integer 1..16.
 * @param p d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z.
 * @param q d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z.
 * @returns Full dimensionless diamond distance.
 */
export function weyl_channel_diamond(d: number, p: number[][], q: number[][]): number {
  return call(() => engine().f64.weylChannelDiamond(dimension("d", d), p.flat().length, p, q));
}

/** Construct the input-first Choi matrix of a Weyl map.
 * @customfunction WEYL_CHANNEL_CHOI
 * @param d Dimension, integer 1..4.
 * @param p d*d finite dimensionless weights in [0,1], Weyl index x*d+z.
 * @returns Dimensionless d^4 complex entries as an interleaved column.
 */
export function weyl_channel_choi(d: number, p: number[][]): number[][] {
  return call(() => column(engine().f64.weylChannelChoi(integer("d", d, 4), p)));
}

/** Compute Pauli probabilities after twirling a channel.
 * @customfunction PAULI_TWIRL
 * @param n Qubit count, integer 1..2.
 * @param j Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels.
 * @returns Dimensionless probability column in base-4 I,X,Y,Z order, first qubit most significant.
 */
export function pauli_twirl(n: number, j: number[][]): number[][] {
  return call(() => column(engine().f64.pauliTwirl(integer("n", n, 2), j)));
}
