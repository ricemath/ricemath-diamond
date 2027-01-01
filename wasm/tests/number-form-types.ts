// Compile-time examples of the generated number-form declarations.
import type { Diamond, ExactInput, Ratio } from '../js/diamond.js';
declare const m: Diamond;
const integer: ExactInput = 1n;
const fraction: Ratio = { num: 1n, den: 2n };
const single: number = m.f64.depolarizingDiamondF32(2, 0, 1);
const rounded: number = m.f64.depolarizingDiamondRatio(2, integer, fraction);
const list: number = m.f64.pauliChannelDiamondRatio(1, 4, [integer, 0n, 0n, 0n], [fraction, fraction, 0n, 0n]);
const matrix: number = m.f32.helstromSuccessRatio(2, fraction, 4, [integer, 0n, 0n, 0n, 0n, 0n, integer, 0n], [integer, 0n, 0n, 0n, 0n, 0n, integer, 0n]);
// @ts-expect-error Real inputs of Ratio methods require bigint or bigint fractions.
m.f64.depolarizingDiamondRatio(2, 0.5, fraction);
// @ts-expect-error Ratio parts cannot be ordinary numbers.
m.f64.depolarizingDiamondRatio(2, { num: 1, den: 2 }, integer);
// @ts-expect-error Counts remain numbers.
m.f64.depolarizingDiamondRatio(2n, integer, fraction);
void [single, rounded, list, matrix];
