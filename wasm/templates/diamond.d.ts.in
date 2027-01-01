/** Number or (nested) list of numbers; written flat, in order. */
export type Arg = number | readonly Arg[];
/** Result of `diamondBounds` and `diamondDistanceBounds`. */
export interface Bounds {
  readonly lower: number;
  readonly upper: number;
}
export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;
export class DiamondError extends Error {
  constructor(status: number, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Functions {
  pauliDiagonalDiamond(...args: Arg[]): number;
  pauliChannelDiamond(...args: Arg[]): number;
  qubitPtmDiamond(...args: Arg[]): number;
  depolarizingDiamond(...args: Arg[]): number;
  unitaryDiamondFromPhases(...args: Arg[]): number;
  unitaryDiamondQubit(...args: Arg[]): number;
  unitaryDiscriminationFromPhases(...args: Arg[]): number;
  unitaryDiscriminationQubit(...args: Arg[]): number;
  hermitianEigenvalues(...args: Arg[]): Float64Array;
  hermitianEigen(...args: Arg[]): Float64Array;
  psdSqrt(...args: Arg[]): Float64Array;
  traceNorm(...args: Arg[]): number;
  operatorNorm(...args: Arg[]): number;
  helstromSuccess(...args: Arg[]): number;
  choiFromKraus(...args: Arg[]): Float64Array;
  choiOfUnitary(...args: Arg[]): Float64Array;
  choiOutputTrace(...args: Arg[]): Float64Array;
  diamondBounds(...args: Arg[]): Bounds;
  diamondDistanceBounds(...args: Arg[]): Bounds;
  diamondLowerAt(...args: Arg[]): number;
  diamondLowerProduct(...args: Arg[]): number;
  pauliTwirl(...args: Arg[]): Float64Array;
  averageGateFidelity(...args: Arg[]): number;
  schattenNorm(...args: Arg[]): number;
  stateFidelity(...args: Arg[]): number;
  weylChannelDiamond(...args: Arg[]): number;
  dephasingDiamond(...args: Arg[]): number;
  weylChannelChoi(...args: Arg[]): Float64Array;
  pauliTransferMatrix(...args: Arg[]): Float64Array;
  processFidelity(...args: Arg[]): number;
  unitarity(...args: Arg[]): number;
  unitaryDiamondCopiesFromPhases(...args: Arg[]): number;
  unitaryDiscriminationCopiesFromPhases(...args: Arg[]): number;
  copiesForPerfectDiscrimination(...args: Arg[]): number;
  pauliChannelDiscrimination(...args: Arg[]): number;
  depolarizingDiscrimination(...args: Arg[]): number;
  qubitPtmDiscrimination(...args: Arg[]): number;
}
export interface Precision extends Readonly<Functions> {
  call(name: string, args: readonly Arg[]): Float64Array;
}
export interface Diamond {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}
/** With no argument, loads the module `ricemath_diamond_wasm.wasm` packaged next to diamond.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Diamond>;
