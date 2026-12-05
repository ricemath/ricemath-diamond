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
