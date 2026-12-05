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

// Zero reaches the core so invalid phases retain their documented precedence.
function copyCount(value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 16777216)
    throw new DiamondError(1, "copies", "must be a finite integer in 0..16777216");
  return value;
}
/** Compute average channel fidelity against the identity.
 * @customfunction AVERAGE_GATE_FIDELITY
 * @param d System dimension, integer 1..4.
 * @param j Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed.
 * @returns Dimensionless average gate fidelity, assuming a trace-preserving channel.
 */
export function average_gate_fidelity(d: number, j: number[][]): number {
  return call(() => engine().f64.averageGateFidelity(integer("d", d, 4), j));
}
/** Compute the full real Pauli transfer matrix.
 * @customfunction PAULI_TRANSFER_MATRIX
 * @param n Qubit count, integer 1..2.
 * @param j Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed.
 * @returns Dimensionless row-major column of 16^n entries, base-4 I,X,Y,Z with first qubit most significant.
 */
export function pauli_transfer_matrix(n: number, j: number[][]): number[][] {
  return call(() => column(engine().f64.pauliTransferMatrix(integer("n", n, 2), j)));
}
/** Compute process fidelity against the identity.
 * @customfunction PROCESS_FIDELITY
 * @param d System dimension, integer 1..4.
 * @param j Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed.
 * @returns Dimensionless process fidelity; positivity and trace preservation are assumed.
 */
export function process_fidelity(d: number, j: number[][]): number {
  return call(() => engine().f64.processFidelity(integer("d", d, 4), j));
}
/** Compute channel unitarity from its Pauli transfer matrix.
 * @customfunction UNITARITY
 * @param n Qubit count, integer 1..2.
 * @param j Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed.
 * @returns Dimensionless unitarity, assuming a trace-preserving channel.
 */
export function unitarity(n: number, j: number[][]): number {
  return call(() => engine().f64.unitarity(integer("n", n, 2), j));
}
/** Compute exact unitary-channel diamond distance.
 * @customfunction UNITARY_DIAMOND_FROM_PHASES
 * @param phases Range of 1..16 finite relative eigenphases in radians, any order.
 * @returns Full dimensionless diamond distance in [0,2].
 */
export function unitary_diamond_from_phases(phases: number[][]): number {
  return call(() => engine().f64.unitaryDiamondFromPhases(phases));
}
/** Compute exact diamond distance between qubit unitary channels.
 * @customfunction UNITARY_DIAMOND_QUBIT
 * @param u Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.
 * @param v Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.
 * @returns Full dimensionless diamond distance in [0,2].
 */
export function unitary_diamond_qubit(u: number[][], v: number[][]): number {
  return call(() => engine().f64.unitaryDiamondQubit(u.flat().length / 2, u, v));
}
/** Compute optimal unitary-channel discrimination success.
 * @customfunction UNITARY_DISCRIMINATION_FROM_PHASES
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param phases Range of 1..16 finite relative eigenphases in radians, any order.
 * @returns Dimensionless success probability in [0,1].
 */
export function unitary_discrimination_from_phases(prior: number, phases: number[][]): number {
  return call(() => engine().f64.unitaryDiscriminationFromPhases(prior, phases));
}
/** Compute optimal qubit unitary-channel discrimination success.
 * @customfunction UNITARY_DISCRIMINATION_QUBIT
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param u Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.
 * @param v Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.
 * @returns Dimensionless success probability in [0,1].
 */
export function unitary_discrimination_qubit(prior: number, u: number[][], v: number[][]): number {
  return call(() => engine().f64.unitaryDiscriminationQubit(prior, u.flat().length / 2, u, v));
}
/** Compute exact diamond distance with parallel channel uses.
 * @customfunction UNITARY_DIAMOND_COPIES_FROM_PHASES
 * @param phases Range of 1..16 finite relative eigenphases in radians, any order.
 * @param copies Positive integer channel-use count, 1..16777216 (wrapper limit).
 * @returns Full dimensionless diamond distance in [0,2].
 */
export function unitary_diamond_copies_from_phases(phases: number[][], copies: number): number {
  return call(() => engine().f64.unitaryDiamondCopiesFromPhases(copyCount(copies), phases));
}
/** Compute discrimination success with parallel channel uses.
 * @customfunction UNITARY_DISCRIMINATION_COPIES_FROM_PHASES
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param phases Range of 1..16 finite relative eigenphases in radians, any order.
 * @param copies Positive integer channel-use count, 1..16777216 (wrapper limit).
 * @returns Dimensionless success probability in [0,1].
 */
export function unitary_discrimination_copies_from_phases(
  prior: number,
  phases: number[][],
  copies: number,
): number {
  return call(() =>
    engine().f64.unitaryDiscriminationCopiesFromPhases(prior, copyCount(copies), phases),
  );
}
/** Find the smallest parallel-use count for perfect discrimination.
 * @customfunction COPIES_FOR_PERFECT_DISCRIMINATION
 * @param phases Range of 1..16 finite relative eigenphases in radians, any order.
 * @returns Positive integer channel-use count, at most 4294967295; #NUM! if none exists within that range.
 */
export function copies_for_perfect_discrimination(phases: number[][]): number {
  return call(() => engine().f64.copiesForPerfectDiscrimination(phases));
}
/** Compute optimal Pauli-channel discrimination success.
 * @customfunction PAULI_CHANNEL_DISCRIMINATION
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param n Qubit count, integer 1..4.
 * @param p Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant.
 * @param q Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant.
 * @returns Dimensionless success probability in [0,1].
 */
export function pauli_channel_discrimination(
  prior: number,
  n: number,
  p: number[][],
  q: number[][],
): number {
  return call(() =>
    engine().f64.pauliChannelDiscrimination(prior, integer("n", n, 4), p.flat().length, p, q),
  );
}
/** Compute optimal depolarizing-channel discrimination success.
 * @customfunction DEPOLARIZING_DISCRIMINATION
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param d System dimension, integer 1..16.
 * @param p Dimensionless finite mixing probability in [0,1].
 * @param q Dimensionless finite mixing probability in [0,1].
 * @returns Dimensionless success probability in [0,1].
 */
export function depolarizing_discrimination(
  prior: number,
  d: number,
  p: number,
  q: number,
): number {
  return call(() => engine().f64.depolarizingDiscrimination(prior, dimension("d", d), p, q));
}
/** Compute discrimination success from qubit Pauli transfer diagonals.
 * @customfunction QUBIT_PTM_DISCRIMINATION
 * @param prior Dimensionless finite prior in [0,1] for the first channel.
 * @param a Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed.
 * @param b Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed.
 * @returns Dimensionless success probability in [0,1].
 */
export function qubit_ptm_discrimination(prior: number, a: number[][], b: number[][]): number {
  return call(() => engine().f64.qubitPtmDiscrimination(prior, a.flat().length, a, b));
}
/** Evaluate a diamond-norm lower bound at a stated input.
 * @customfunction DIAMOND_LOWER_AT
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param j Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.
 * @param sigma Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max|lambda|.
 * @returns Nonnegative lower bound, dimensionless for channel differences.
 */
export function diamond_lower_at(
  d_in: number,
  d_out: number,
  j: number[][],
  sigma: number[][],
): number {
  return call(() =>
    engine().f64.diamondLowerAt(
      dimension("d_in", d_in),
      dimension("d_out", d_out),
      j.flat().length / 2,
      j,
      sigma,
    ),
  );
}
/** Evaluate a diamond-norm lower bound at a stated input.
 * @customfunction DIAMOND_LOWER_PRODUCT
 * @param d_in Input dimension, integer 1..16; d_in*d_out at most 16.
 * @param d_out Output dimension, integer 1..16.
 * @param j Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.
 * @param ket Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12.
 * @returns Nonnegative lower bound, dimensionless for channel differences.
 */
export function diamond_lower_product(
  d_in: number,
  d_out: number,
  j: number[][],
  ket: number[][],
): number {
  return call(() =>
    engine().f64.diamondLowerProduct(
      dimension("d_in", d_in),
      dimension("d_out", d_out),
      j.flat().length / 2,
      j,
      ket,
    ),
  );
}
