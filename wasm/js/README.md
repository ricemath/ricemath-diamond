# @ricemath/diamond

JavaScript wrapper of the WebAssembly module of the Rust crate `ricemath-diamond`: quantum channel
diamond-norm distances, Choi-matrix bounds, Pauli noise, Helstrom discrimination and gate fidelity.
The package holds the module `ricemath_diamond_wasm.wasm`; the wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/diamond
```

## Example (Node 22 or later)

```js
import { load, DiamondError } from '@ricemath/diamond';

const m = await load(); // no argument: loads the packaged .wasm file
console.log('version', m.version);
console.log('depolarizingDiamond', m.f64.depolarizingDiamond(2, 0.1, 0.2));
try {
  m.f64.traceNorm(2, [1, 0]); // wrong length
} catch (e) {
  if (e instanceof DiamondError) console.log('error', e.status, e.code, e.reason);
}
```

`load(bytes)` also accepts the module bytes or a compiled `WebAssembly.Module`. In a browser, `load()` fetches
the .wasm file next to `diamond.js`.

The module ABI, the function table and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-diamond-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in this package.
