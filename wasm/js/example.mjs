// Example of docs/wasm.md: node wasm/js/example.mjs <path of the .wasm file>
import { readFileSync } from 'node:fs';
import { load, DiamondError } from './diamond.js';

const m = await load(readFileSync(process.argv[2]));
const { f64 } = m;
const diag = [1, 0, 0, 0, 0, 0, 2, 0]; // complex 2x2: diag(1, 2)

console.log('version', m.version);
console.log('depolarizingDiamond', f64.depolarizingDiamond(2, 0.1, 0.2));
console.log('dephasingDiamond', f64.dephasingDiamond(2, 0.1, 0.2));
console.log('unitaryDiamondFromPhases', f64.unitaryDiamondFromPhases([0, 1]));
console.log('traceNorm', f64.traceNorm(2, diag));
console.log('operatorNorm', f64.operatorNorm(2, diag));
try {
  f64.traceNorm(2, [1, 0]); // wrong length
} catch (e) {
  if (!(e instanceof DiamondError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
