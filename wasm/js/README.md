# @ricemath/diamond

This package calculates diamond-norm distances of quantum channels, Choi-matrix bounds, Pauli noise, Helstrom discrimination and gate fidelity.
Every number comes from the packaged `ricemath_diamond_wasm.wasm` file. The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/diamond
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load, DiamondError } from '@ricemath/diamond';

const m = await load(); // no argument: loads the packaged .wasm file
console.log('depolarizingDiamond', m.f64.depolarizingDiamond(2, 0.1, 0.2));
// depolarizingDiamond 0.15000000000000002
console.log('dephasingDiamond', m.f64.dephasingDiamond(2, 0.1, 0.2));
// dephasingDiamond 0.1
try {
  m.f64.traceNorm(2, [1, 0]); // wrong length
} catch (e) {
  if (e instanceof DiamondError) console.log('error', e.status, e.code, e.input, e.reason);
}
// error 513 invalid_input a has the wrong length
```

## Example (browser)

`load()` with no argument finds the `.wasm` file next to `diamond.js`. It uses the URL of `diamond.js` to do this.
A bundler can move the `.wasm` file. Then fetch the file yourself and pass the bytes or a compiled `WebAssembly.Module` to `load`.

```js
import { load } from '@ricemath/diamond';

const bytes = await (await fetch('/assets/ricemath_diamond_wasm.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compile(bytes));
console.log(m.f64.depolarizingDiamond(2, 0.1, 0.2));
```

## Functions

`load` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members. Each member is one function. `call(name, args)` calls a function by its snake_case name.
An argument is a number or a list of numbers. Write lists flat, in order. A complex entry is two numbers (re, im). A matrix is row-major.
A function gives a number, a `Float64Array`, or `{ lower, upper }`.

| Function or group | Result | Use |
| --- | --- | --- |
| `pauliDiagonalDiamond`, `pauliChannelDiamond`, `qubitPtmDiamond` | number | Diamond norm of a Pauli channel. |
| `depolarizingDiamond`, `dephasingDiamond`, `weylChannelDiamond` | number | Diamond norm of a depolarizing, dephasing or Weyl channel. |
| `unitaryDiamondFromPhases`, `unitaryDiamondQubit`, `unitaryDiamondCopiesFromPhases` | number | Diamond norm of a unitary channel. |
| `unitaryDiscriminationFromPhases`, `unitaryDiscriminationQubit`, `unitaryDiscriminationCopiesFromPhases`, `copiesForPerfectDiscrimination` | number | Discrimination of unitary channels. |
| `pauliChannelDiscrimination`, `depolarizingDiscrimination`, `qubitPtmDiscrimination` | number | Discrimination of Pauli, depolarizing and qubit PTM channels. |
| `hermitianEigenvalues`, `hermitianEigen`, `psdSqrt` | `Float64Array` | Eigenvalues, eigenvectors and square root. |
| `traceNorm`, `operatorNorm`, `schattenNorm` | number | Matrix norms. |
| `helstromSuccess`, `stateFidelity` | number | State discrimination and fidelity. |
| `choiFromKraus`, `choiOfUnitary`, `choiOutputTrace`, `weylChannelChoi` | `Float64Array` | Choi matrices. |
| `diamondBounds`, `diamondDistanceBounds` | `{ lower, upper }` | Bounds of the diamond norm. |
| `diamondLowerAt`, `diamondLowerProduct` | number | Lower bounds from an input witness. |
| `pauliTwirl`, `pauliTransferMatrix` | `Float64Array` | Twirl and Pauli transfer matrix. |
| `averageGateFidelity`, `processFidelity`, `unitarity` | number | Gate fidelity and unitarity. |

The package also exports `STATUS`, `DiamondError` and `load`.

## Errors

A failed call throws `DiamondError`. It extends `Error`. It has these fields:

- `status`: the numeric code.
- `code`: the name of the kind.
- `input`: the name of the argument that failed.
- `reason`: the reason as text.

`STATUS` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
For an error in an argument, `status` is the kind plus 256 times the 1-based position of the argument. For example, 513 is `invalid_input` for the second argument.
`BAD_CALL` (100) is a wrong argument count or an unknown function name.
A panic in the core is a `WebAssembly.RuntimeError`, not a `DiamondError`. Call `load()` again after it.

## Numbers and accuracy

- `f64` calls the core in 64-bit floats. `f32` rounds each float argument to 32 bits, calls the core in 32 bits and widens the result to 64 bits.
- A value must be a finite number inside the limit of the function. A count is an integer from 0 to 16777216.
- The module keeps its state in one instance. Use one instance for each thread.
- The fixtures of the project check these numbers against the native build with the same bits.
- The fixture bounds are `k*eps*scale`. They check the fixture cases. They are not general error guarantees.

## Documentation

The module ABI, the function table with the argument lists and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-diamond/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in this package.
