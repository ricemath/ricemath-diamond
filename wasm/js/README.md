# @ricemath/diamond, for JavaScript and TypeScript

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 737b90cabf639381d794df8c54bc399666b52b49

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

This package is the JavaScript and TypeScript form of the library. It has types for every function. Every number comes from a packaged `ricemath_diamond_wasm.wasm` file. The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/diamond
```

- Version: 0.1.2.
- Node 22 or later, or a browser with WebAssembly.
- The package is an ES module only. It has no `require` entry.
- Import line: `import { load, DiamondError } from '@ricemath/diamond';`

## Quick start

Node. `load()` with no argument loads the packaged `.wasm` file.

```js
import { load } from '@ricemath/diamond';

const m = await load(); // no argument: loads the packaged .wasm file
console.log('depolarizingDiamond', m.f64.depolarizingDiamond(2, 0.1, 0.2));
console.log('dephasingDiamond', m.f64.dephasingDiamond(2, 0.1, 0.2));
```

```text
depolarizingDiamond 0.15000000000000002
dephasingDiamond 0.1
```

A bad input throws `DiamondError`:

```js
import { load, DiamondError } from '@ricemath/diamond';

const m = await load();
try {
  m.f64.traceNorm(2, [1, 0]); // wrong length
} catch (e) {
  if (e instanceof DiamondError) console.log('error', e.status, e.code, e.input, e.reason);
}
```

```text
error 513 invalid_input a has the wrong length
```

Browser. `load()` with no argument finds the `.wasm` file next to `diamond.js`. It uses the URL of `diamond.js` to do this.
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
A slice that is followed by another slice has a length prefix: a count of entries, before the slice.
A function gives a number, a `Float64Array`, or `{ lower, upper }`. A function that has an output list in C gives a `Float64Array` here.
The package also exports `STATUS`, `DiamondError` and `load`.

| Function | Result | Use |
| --- | --- | --- |
| [`pauliDiagonalDiamond`](#paulidiagonaldiamond) | number | Gives the exact diamond norm of a channel built from Pauli operations with weights. |
| [`pauliChannelDiamond`](#paulichanneldiamond) | number | Tells you how far apart two Pauli channels are. |
| [`qubitPtmDiamond`](#qubitptmdiamond) | number | Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. |
| [`depolarizingDiamond`](#depolarizingdiamond) | number | Tells you how far apart two depolarizing channels are. |
| [`unitaryDiamondFromPhases`](#unitarydiamondfromphases) | number | Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". |
| [`unitaryDiamondQubit`](#unitarydiamondqubit) | number | Tells you how far apart two one-qubit gates are, from their matrices. |
| [`unitaryDiscriminationFromPhases`](#unitarydiscriminationfromphases) | number | Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". |
| [`unitaryDiscriminationQubit`](#unitarydiscriminationqubit) | number | Tells you the best chance to guess which of two one-qubit gates you hold. |
| [`hermitianEigenvalues`](#hermitianeigenvalues) | `Float64Array` | Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. |
| [`hermitianEigen`](#hermitianeigen) | `Float64Array` | Finds the eigenvalues of a matrix and also the direction that goes with each one. |
| [`psdSqrt`](#psdsqrt) | `Float64Array` | Finds the square root of a matrix that has no negative eigenvalue. |
| [`traceNorm`](#tracenorm) | number | Gives the total size of a matrix: it adds the absolute values of all eigenvalues. |
| [`operatorNorm`](#operatornorm) | number | Gives the largest size that a matrix can stretch anything by. |
| [`helstromSuccess`](#helstromsuccess) | number | Tells you the best chance to name the right state when you hold one of two known states. |
| [`choiFromKraus`](#choifromkraus) | `Float64Array` | Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. |
| [`choiOfUnitary`](#choiofunitary) | `Float64Array` | Gives the Choi matrix of one perfect gate. |
| [`choiOutputTrace`](#choioutputtrace) | `Float64Array` | Sums out the output part of a Choi matrix. |
| [`diamondBounds`](#diamondbounds) | `{ lower, upper }` | Gives a lower and an upper limit for the diamond norm of one map. |
| [`diamondDistanceBounds`](#diamonddistancebounds) | `{ lower, upper }` | Gives a lower and an upper limit for how far apart two channels are. |
| [`diamondLowerAt`](#diamondlowerat) | number | Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. |
| [`diamondLowerProduct`](#diamondlowerproduct) | number | Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. |
| [`pauliTwirl`](#paulitwirl) | `Float64Array` | Turns a channel into the Pauli channel that has the same average error. |
| [`averageGateFidelity`](#averagegatefidelity) | number | Tells you how close a channel is to doing nothing, on average over all input states. |
| [`schattenNorm`](#schattennorm) | number | Finds the Schatten p-norm of a Hermitian matrix. |
| [`stateFidelity`](#statefidelity) | number | Tells how close two quantum states are. |
| [`weylChannelDiamond`](#weylchanneldiamond) | number | Finds the diamond distance between two Weyl channels of size `d`. |
| [`dephasingDiamond`](#dephasingdiamond) | number | Finds the diamond distance between two dephasing channels of size `d`. |
| [`weylChannelChoi`](#weylchannelchoi) | `Float64Array` | Builds the Choi matrix of a Weyl channel of size `d`, from its `d * d` probabilities. |
| [`pauliTransferMatrix`](#paulitransfermatrix) | `Float64Array` | Builds the Pauli transfer matrix of a channel from its Choi matrix. |
| [`processFidelity`](#processfidelity) | number | Tells how close a channel is to the perfect "do nothing" channel. |
| [`unitarity`](#unitarity) | number | Tells how much of the purity of a state a channel keeps. |
| [`unitaryDiamondCopiesFromPhases`](#unitarydiamondcopiesfromphases) | number | Finds the diamond distance between two gates when you use `copies` copies of each gate side by side. |
| [`unitaryDiscriminationCopiesFromPhases`](#unitarydiscriminationcopiesfromphases) | number | Finds the best chance to name the right gate when you can use `copies` copies of it. |
| [`copiesForPerfectDiscrimination`](#copiesforperfectdiscrimination) | number | Counts the copies of a gate that you need to name the right gate with certainty. |
| [`pauliChannelDiscrimination`](#paulichanneldiscrimination) | number | Finds the best chance to name the right one of two Pauli channels, with a first guess `prior`. |
| [`depolarizingDiscrimination`](#depolarizingdiscrimination) | number | Finds the best chance to name the right one of two depolarizing channels of size `d`, with a first guess `prior`. |
| [`qubitPtmDiscrimination`](#qubitptmdiscrimination) | number | Finds the best chance to name the right one of two one-qubit channels given as Pauli transfer matrix entries, with a first guess `prior`. |

### Shared values for the examples

Each example below runs after this block. The page test runs each pair of blocks and compares the output.

```js
import { load } from '@ricemath/diamond';

const m = await load();
// A complex n by n matrix, flat and row by row. Each entry is [row, column, re, im].
const matrix = (n, entries) => {
  const a = new Array(2 * n * n).fill(0);
  for (const [r, c, re, im] of entries) { a[2 * (r * n + c)] = re; a[2 * (r * n + c) + 1] = im; }
  return a;
};
const J_ID = matrix(4, [[0, 0, 1, 0], [0, 3, 1, 0], [3, 0, 1, 0], [3, 3, 1, 0]]); // Choi matrix of the identity channel
const J_DEPH = matrix(4, [[0, 0, 1, 0], [0, 3, 0.9, 0], [3, 0, 0.9, 0], [3, 3, 1, 0]]); // Choi matrix of a dephasing channel
const J_DIFF = matrix(4, [[0, 3, 0.1, 0], [3, 0, 0.1, 0]]); // J_ID minus J_DEPH
const H = matrix(2, [[0, 0, 0.7071067811865476, 0], [0, 1, 0.7071067811865476, 0], [1, 0, 0.7071067811865476, 0], [1, 1, -0.7071067811865476, 0]]); // Hadamard gate
const X = matrix(2, [[0, 1, 1, 0], [1, 0, 1, 0]]); // Pauli X gate
const A = matrix(2, [[0, 0, 2, 0], [0, 1, 0, 1], [1, 0, 0, -1], [1, 1, 2, 0]]); // Hermitian, eigenvalues 1 and 3
const RHO0 = matrix(2, [[0, 0, 1, 0]]); // state |0>
const PLUS = matrix(2, [[0, 0, 0.5, 0], [0, 1, 0.5, 0], [1, 0, 0.5, 0], [1, 1, 0.5, 0]]); // state |+>
const KRAUS = [...matrix(2, [[0, 0, 0.9486832980505138, 0], [1, 1, 0.9486832980505138, 0]]),
  ...matrix(2, [[0, 1, 0.31622776601683794, 0], [1, 0, 0.31622776601683794, 0]])]; // two Kraus operators
const KET = [1, 0, 0, 0]; // one complex vector, |0>
const PHASES = [0, 0.5]; // eigenphases in radians
const P1 = [0.9, 0.05, 0.03, 0.02], P2 = [0.8, 0.1, 0.05, 0.05]; // Pauli probabilities I, X, Y, Z
const WEIGHTS = [1, 0.5, 0.25, 0.125]; // Pauli weights
const PTM_A = [0.9, 0.9, 0.8], PTM_B = [0.8, 0.8, 0.7]; // X, Y and Z entries of a qubit PTM
```

### pauliDiagonalDiamond

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `m.f64.pauliDiagonalDiamond(n, c)`. The `f32` form is `m.f32.pauliDiagonalDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | the number of qubits, a count from 1 to 4 | integer, 1 to 4 |
| `c` | `number[]` | see meaning | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). The weights can be negative | finite numbers; length as in the meaning |

- **Result:** `number`. The sum of the absolute values of the weights, with no unit.
- **Errors:** `invalid_input` (kind 1) when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.pauliDiagonalDiamond(1, WEIGHTS));
console.log(m.f32.pauliDiagonalDiamond(1, WEIGHTS));
```

```text
1.875
1.875
```

- **Method:** sums the absolute values of the weights.

### pauliChannelDiamond

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `m.f64.pauliChannelDiamond(n, p_len, p, q)`. The `f32` form is `m.f32.pauliChannelDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | the number of qubits, a count from 1 to 4 | integer, 1 to 4 |
| `p_len` | `number` | count | the number of entries of `p` | integer, the real length of `p` |
| `p` | `number[]` | see meaning | `4^n` probabilities of the first channel, each from 0 to 1, in the order I, X, Y, Z for each qubit | finite numbers; length as in the meaning |
| `q` | `number[]` | see meaning | the probabilities of the second channel, in the same form | finite numbers; length as in the meaning |

- **Result:** `number`. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:** `invalid_input` (kind 1) when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.pauliChannelDiamond(1, 4, P1, P2));
console.log(m.f32.pauliChannelDiamond(1, 4, P1, P2));
```

```text
0.19999999999999998
0.19999995827674866
```

- **Method:** sums the absolute differences of the probabilities.

### qubitPtmDiamond

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `m.f64.qubitPtmDiamond(a_len, a, b)`. The `f32` form is `m.f32.qubitPtmDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a_len` | `number` | count | the number of entries of `a` | integer, the real length of `a` |
| `a` | `number[]` | see meaning | three finite numbers for the X, Y and Z entries of the first channel, with no unit. The identity entry is always 1 | finite numbers; length as in the meaning |
| `b` | `number[]` | see meaning | three numbers for the second channel, in the same form | finite numbers; length as in the meaning |

- **Result:** `number`. The diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** `invalid_input` (kind 1) when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.qubitPtmDiamond(3, PTM_A, PTM_B));
console.log(m.f32.qubitPtmDiamond(3, PTM_A, PTM_B));
```

```text
0.15000000000000002
0.1499999761581421
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### depolarizingDiamond

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `m.f64.depolarizingDiamond(d, p, q)`. The `f32` form is `m.f32.depolarizingDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count from 1 to 16. It is the dimension, and not the number of qubits | integer 1 to 16 |
| `p` | `number` | none | the weight of the first channel, a finite number with no unit | finite |
| `q` | `number` | none | the weight of the second channel, in the same form | finite |

- **Result:** `number`. The diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; or `p` or `q` is not finite. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.depolarizingDiamond(2, 0.1, 0.2));
console.log(m.f32.depolarizingDiamond(2, 0.1, 0.2));
```

```text
0.15000000000000002
0.15000000596046448
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### unitaryDiamondFromPhases

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `m.f64.unitaryDiamondFromPhases(phases)`. The `f32` form is `m.f32.unitaryDiamondFromPhases(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phases` | `number[]` | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. Their order and a common shift do not matter | finite numbers; length as in the meaning |

- **Result:** `number`. The diamond distance, a number from 0 to 2, with no unit.
- **Errors:** `invalid_input` (kind 1) when `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiamondFromPhases(PHASES));
console.log(m.f32.unitaryDiamondFromPhases(PHASES));
```

```text
0.4948079185090459
0.4948079288005829
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### unitaryDiamondQubit

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `m.f64.unitaryDiamondQubit(u_len, u, v)`. The `f32` form is `m.f32.unitaryDiamondQubit(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u_len` | `number` | count | the number of entries of `u` | integer, the real length of `u` |
| `u` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry | finite numbers; length as in the meaning |
| `v` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the second gate, in the same form | finite numbers; length as in the meaning |

- **Result:** `number`. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** `invalid_input` (kind 1) when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiamondQubit(4, H, X));
console.log(m.f32.unitaryDiamondQubit(4, H, X));
```

```text
1.4142135623730951
1.4142135381698608
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### unitaryDiscriminationFromPhases

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `m.f64.unitaryDiscriminationFromPhases(prior, phases)`. The `f32` form is `m.f32.unitaryDiscriminationFromPhases(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first gate, a finite number from 0 to 1 | 0 to 1 |
| `phases` | `number[]` | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate | finite numbers; length as in the meaning |

- **Result:** `number`. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** `invalid_input` (kind 1) when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiscriminationFromPhases(0.5, PHASES));
console.log(m.f32.unitaryDiscriminationFromPhases(0.5, PHASES));
```

```text
0.6237019796272615
0.6237019896507263
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### unitaryDiscriminationQubit

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `m.f64.unitaryDiscriminationQubit(prior, u_len, u, v)`. The `f32` form is `m.f32.unitaryDiscriminationQubit(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first gate, a finite number from 0 to 1 | 0 to 1 |
| `u_len` | `number` | count | the number of entries of `u` | integer, the real length of `u` |
| `u` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the first gate, 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry | finite numbers; length as in the meaning |
| `v` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the second gate, in the same form | finite numbers; length as in the meaning |

- **Result:** `number`. The best success probability, from 0 to 1.
- **Errors:** `invalid_input` (kind 1) when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiscriminationQubit(0.5, 4, H, X));
console.log(m.f32.unitaryDiscriminationQubit(0.5, 4, H, X));
```

```text
0.8535533905932737
0.8535534143447876
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### hermitianEigenvalues

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `m.f64.hermitianEigenvalues(d, a)`. The `f32` form is `m.f32.hermitianEigenvalues(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian. Its unit is your unit | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The eigenvalues, in rising order, in the unit of `a`.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.hermitianEigenvalues(2, A);
console.log(r.length, r.slice(0, 4));
```

```text
2 Float64Array(2) [ 1, 3 ]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### hermitianEigen

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `m.f64.hermitianEigen(d, a)`. The `f32` form is `m.f32.hermitianEigen(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The eigenvalues, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.hermitianEigen(2, A);
console.log(r.length, r.slice(0, 4));
```

```text
10 Float64Array(4) [ 1, 3, 0.7071067811865475, 0 ]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### psdSqrt

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `m.f64.psdSqrt(d, a)`. The `f32` form is `m.f32.psdSqrt(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix, `d * d` complex numbers, row by row. Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The root matrix. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; an eigenvalue is clearly negative; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.psdSqrt(2, A);
console.log(r.length, r.slice(0, 4));
```

```text
8 Float64Array(4) [ 1.3660254037844384, 0, 0, 0.3660254037844385 ]
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### traceNorm

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `m.f64.traceNorm(d, a)`. The `f32` form is `m.f32.traceNorm(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | finite numbers; length as in the meaning |

- **Result:** `number`. One number, 0 or more, in the unit of `a`.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.traceNorm(2, A));
console.log(m.f32.traceNorm(2, A));
```

```text
4
4
```

- **Method:** sums the absolute values of the eigenvalues.

### operatorNorm

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `m.f64.operatorNorm(d, a)`. The `f32` form is `m.f32.operatorNorm(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the matrix size, a count from 1 to 16 | integer 1 to 16 |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix, `d * d` complex numbers, row by row. All numbers are finite. The matrix must be Hermitian | finite numbers; length as in the meaning |

- **Result:** `number`. One number, 0 or more, in the unit of `a`.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.operatorNorm(2, A));
console.log(m.f32.operatorNorm(2, A));
```

```text
3
3
```

- **Method:** takes the largest absolute value of the eigenvalues.

### helstromSuccess

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `m.f64.helstromSuccess(d, prior, rho_len, rho, sigma)`. The `f32` form is `m.f32.helstromSuccess(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the state size, a count from 1 to 16 | integer 1 to 16 |
| `prior` | `number` | none | the first guess for the first state, from 0 to 1 | 0 to 1 |
| `rho_len` | `number` | count | the number of entries of `rho` | integer, the real length of `rho` |
| `rho` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the first state, `d * d` complex numbers, Hermitian, row by row | finite numbers; length as in the meaning |
| `sigma` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the second state, in the same form | finite numbers; length as in the meaning |

- **Result:** `number`. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.helstromSuccess(2, 0.5, 4, RHO0, PLUS));
console.log(m.f32.helstromSuccess(2, 0.5, 4, RHO0, PLUS));
```

```text
0.8535533905932737
0.8535534143447876
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### choiFromKraus

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `m.f64.choiFromKraus(d_in, d_out, kraus)`. The `f32` form is `m.f32.choiFromKraus(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `kraus` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | one or more blocks, each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The Choi matrix, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or . Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.choiFromKraus(2, 2, KRAUS);
console.log(r.length, r.slice(0, 4));
```

```text
32 Float64Array(4) [ 0.8999999999999999, 0, 0, 0 ]
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### choiOfUnitary

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `m.f64.choiOfUnitary(d, u)`. The `f32` form is `m.f32.choiOfUnitary(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the gate size, a count from 1 to 16, with `d * d` at most 16 | integer 1 to 16 |
| `u` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the unitary, `d * d` complex numbers, row by row, all finite. Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244) | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The Choi matrix, with no scaling. Its trace is `d`.
- **Errors:** `invalid_input` (kind 1) when `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or . Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.choiOfUnitary(2, H);
console.log(r.length, r.slice(0, 4));
```

```text
32 Float64Array(4) [ 0.5000000000000001, 0, 0.5000000000000001, 0 ]
```

- **Method:** the Kraus form with one block, `u`.

### choiOutputTrace

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `m.f64.choiOutputTrace(d_in, d_out, j)`. The `f32` form is `m.f32.choiOutputTrace(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix, `(d_in * d_out)^2` complex numbers that are finite, row by row | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. A `d_in` by `d_in` matrix. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or . Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.choiOutputTrace(2, 2, J_ID);
console.log(r.length, r.slice(0, 4));
```

```text
8 Float64Array(4) [ 1, 0, 0, 0 ]
```

- **Method:** adds the entries of `j` that have the same output index.

### diamondBounds

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `m.f64.diamondBounds(d_in, d_out, j)`. The `f32` form is `m.f32.diamondBounds(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix with no scaling, `(d_in * d_out)^2` complex numbers, Hermitian, row by row | finite numbers; length as in the meaning |

- **Result:** `{ lower, upper }` (two `number` fields: `lower` and `upper`). A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.diamondBounds(2, 2, J_ID));
```

```text
{ lower: 1, upper: 1 }
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### diamondDistanceBounds

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `m.f64.diamondDistanceBounds(d_in, d_out, j1_len, j1, j2)`. The `f32` form is `m.f32.diamondDistanceBounds(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j1_len` | `number` | count | the number of entries of `j1` | integer, the real length of `j1` |
| `j1` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the first Choi matrix with no scaling, Hermitian, `(d_in * d_out)^2` complex numbers | finite numbers; length as in the meaning |
| `j2` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the second Choi matrix, in the same form | finite numbers; length as in the meaning |

- **Result:** `{ lower, upper }` (two `number` fields: `lower` and `upper`). A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.
- **Errors:** `invalid_input` (kind 1) when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.diamondDistanceBounds(2, 2, 16, J_ID, J_DEPH));
```

```text
{ lower: 0.09999999999999998, upper: 0.09999999999999998 }
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### diamondLowerAt

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `m.f64.diamondLowerAt(d_in, d_out, j_len, j, sigma)`. The `f32` form is `m.f32.diamondLowerAt(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j_len` | `number` | count | the number of entries of `j` | integer, the real length of `j` |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | finite numbers; length as in the meaning |
| `sigma` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the input state, `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue | finite numbers; length as in the meaning |

- **Result:** `number`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `invalid_input` (kind 1) when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.diamondLowerAt(2, 2, 16, J_DIFF, RHO0));
console.log(m.f32.diamondLowerAt(2, 2, 16, J_DIFF, RHO0));
```

```text
0
0
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### diamondLowerProduct

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `m.f64.diamondLowerProduct(d_in, d_out, j_len, j, ket)`. The `f32` form is `m.f32.diamondLowerProduct(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d_in` | `number` | count | the input size, a count from 1 to 16 | integer 1 to 16 |
| `d_out` | `number` | count | the output size, a count from 1 to 16. The product `d_in * d_out` is at most 16 | integer 1 to 16; d_in × d_out at most 16 |
| `j_len` | `number` | count | the number of entries of `j` | integer, the real length of `j` |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Hermitian Choi matrix of the difference, `(d_in * d_out)^2` complex numbers | finite numbers; length as in the meaning |
| `ket` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | `d_in` complex amplitudes, finite, with squared length 1 within 2^-12 | finite numbers; length as in the meaning |

- **Result:** `number`. One number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `invalid_input` (kind 1) when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. The text `no_value` (kind 2) names the case of a calculation that does not finish. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.diamondLowerProduct(2, 2, 16, J_DIFF, KET));
console.log(m.f32.diamondLowerProduct(2, 2, 16, J_DIFF, KET));
```

```text
0
0
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### pauliTwirl

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `m.f64.pauliTwirl(n, j)`. The `f32` form is `m.f32.pauliTwirl(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | the number of qubits, 1 or 2 | integer, 1 to 4 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers, where `d = 2^n` | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The probabilities, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** `invalid_input` (kind 1) when `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or . Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.pauliTwirl(1, J_ID);
console.log(r.length, r.slice(0, 4));
```

```text
4 Float64Array(4) [ 1, 0, 0, 0 ]
```

- **Method:** projects the Choi matrix on each Pauli operation.

### averageGateFidelity

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `m.f64.averageGateFidelity(d, j)`. The `f32` form is `m.f32.averageGateFidelity(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count from 1 to 4. It is the dimension, and not the number of qubits | integer 1 to 16 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix with no scaling, Hermitian, with `d^4` finite complex numbers | finite numbers; length as in the meaning |

- **Result:** `number`. A number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** `invalid_input` (kind 1) when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.averageGateFidelity(2, J_ID));
console.log(m.f32.averageGateFidelity(2, J_ID));
```

```text
1
1
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### schattenNorm

- **In plain words:** Finds the Schatten p-norm of a Hermitian matrix. It is the p-th root of the sum of the p-th powers of the absolute eigenvalues. Use it when you need a matrix size other than the trace norm or the operator norm.
- **Call:** `m.f64.schattenNorm(d, p, a)`. The `f32` form is `m.f32.schattenNorm(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `p` | `number` | none | a weight or a probability list | finite |
| `a` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the matrix or the entries | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.schattenNorm(2, 2, A));
console.log(m.f32.schattenNorm(2, 2, A));
```

```text
3.1622776601683795
3.1622776985168457
```

- **Method:** Eigenvalues of the matrix, then the p-norm of their absolute values.

### stateFidelity

- **In plain words:** Tells how close two quantum states are. The answer is from 0 (states with no overlap) to 1 (the same state).
- **Call:** `m.f64.stateFidelity(d, rho_len, rho, sigma)`. The `f32` form is `m.f32.stateFidelity(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `rho_len` | `number` | count | the number of entries of `rho` | integer, the real length of `rho` |
| `rho` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | rho | finite numbers; length as in the meaning |
| `sigma` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | sigma | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.stateFidelity(2, 4, RHO0, PLUS));
console.log(m.f32.stateFidelity(2, 4, RHO0, PLUS));
```

```text
0.5000000000000001
0.4999999701976776
```

- **Method:** The square of the trace of the square root of sqrt(rho) sigma sqrt(rho), from eigen-decompositions.

### weylChannelDiamond

- **In plain words:** Finds the diamond distance between two Weyl channels of size `d`. A Weyl channel applies one of `d * d` shift-and-phase operations at random. Each operation has a probability.
- **Call:** `m.f64.weylChannelDiamond(d, p_len, p, q)`. The `f32` form is `m.f32.weylChannelDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `p_len` | `number` | count | the number of entries of `p` | integer, the real length of `p` |
| `p` | `number[]` | see meaning | a weight or a probability list | finite numbers; length as in the meaning |
| `q` | `number[]` | see meaning | the second weight or probability list | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.weylChannelDiamond(2, 4, P1, P2));
console.log(m.f32.weylChannelDiamond(2, 4, P1, P2));
```

```text
0.19999999999999998
0.19999995827674866
```

- **Method:** Closed formula for the difference of the two probability lists. No solver.

### dephasingDiamond

- **In plain words:** Finds the diamond distance between two dephasing channels of size `d`. A dephasing channel loses the phase of a system with some weight.
- **Call:** `m.f64.dephasingDiamond(d, p, q)`. The `f32` form is `m.f32.dephasingDiamond(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `p` | `number` | none | a weight or a probability list | finite |
| `q` | `number` | none | the second weight or probability list | finite |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.dephasingDiamond(2, 0.1, 0.2));
console.log(m.f32.dephasingDiamond(2, 0.1, 0.2));
```

```text
0.1
0.10000000149011612
```

- **Method:** Closed formula for dephasing channels. No solver.

### weylChannelChoi

- **In plain words:** Builds the Choi matrix of a Weyl channel of size `d`, from its `d * d` probabilities. Use it to pass a Weyl channel to a function that takes a Choi matrix.
- **Call:** `m.f64.weylChannelChoi(d, p)`. The `f32` form is `m.f32.weylChannelChoi(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `p` | `number[]` | see meaning | a weight or a probability list | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The list of numbers, flat; each complex entry is two numbers (re, im).
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.weylChannelChoi(2, P1);
console.log(r.length, r.slice(0, 4));
```

```text
32 Float64Array(4) [ 0.9500000000000001, 0, 0, 0 ]
```

- **Method:** Sum of the Weyl operations, weighted by their probabilities.

### pauliTransferMatrix

- **In plain words:** Builds the Pauli transfer matrix of a channel from its Choi matrix. The matrix shows how the channel changes each Pauli operation.
- **Call:** `m.f64.pauliTransferMatrix(n, j)`. The `f32` form is `m.f32.pauliTransferMatrix(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | the number of qubits, a count | integer, 1 to 4 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix, complex numbers row by row | finite numbers; length as in the meaning |

- **Result:** `Float64Array`. The list of numbers, flat; each complex entry is two numbers (re, im).
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
const r = m.f64.pauliTransferMatrix(1, J_ID);
console.log(r.length, r.slice(0, 4));
```

```text
16 Float64Array(4) [ 1, 0, 0, 0 ]
```

- **Method:** Trace of each Pauli operation pair against the Choi matrix.

### processFidelity

- **In plain words:** Tells how close a channel is to the perfect "do nothing" channel. The answer is from 0 to 1, and 1 means no change.
- **Call:** `m.f64.processFidelity(d, j)`. The `f32` form is `m.f32.processFidelity(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix, complex numbers row by row | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.processFidelity(2, J_ID));
console.log(m.f32.processFidelity(2, J_ID));
```

```text
1
1
```

- **Method:** Overlap of the Choi matrix with the identity channel.

### unitarity

- **In plain words:** Tells how much of the purity of a state a channel keeps. The answer is 1 for a noise-free gate and less for noise.
- **Call:** `m.f64.unitarity(n, j)`. The `f32` form is `m.f32.unitarity(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | count | the number of qubits, a count | integer, 1 to 4 |
| `j` | `number[]` (flat; 2 numbers for each complex entry) | see meaning | the Choi matrix, complex numbers row by row | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitarity(1, J_ID));
console.log(m.f32.unitarity(1, J_ID));
```

```text
1
1
```

- **Method:** Squared size of the non-identity part of the Pauli transfer matrix, scaled.

### unitaryDiamondCopiesFromPhases

- **In plain words:** Finds the diamond distance between two gates when you use `copies` copies of each gate side by side. The gates come as eigenphases.
- **Call:** `m.f64.unitaryDiamondCopiesFromPhases(copies, phases)`. The `f32` form is `m.f32.unitaryDiamondCopiesFromPhases(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `copies` | `number` | count | the number of copies, a count | integer, at least 1 |
| `phases` | `number[]` | radian | eigenphases of the first gate's conjugate times the second gate | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiamondCopiesFromPhases(3, PHASES));
console.log(m.f32.unitaryDiamondCopiesFromPhases(3, PHASES));
```

```text
1.3632775200466682
1.363277554512024
```

- **Method:** Closed formula for unitary channels, with the phases repeated for the copies.

### unitaryDiscriminationCopiesFromPhases

- **In plain words:** Finds the best chance to name the right gate when you can use `copies` copies of it. The gates come as eigenphases.
- **Call:** `m.f64.unitaryDiscriminationCopiesFromPhases(prior, copies, phases)`. The `f32` form is `m.f32.unitaryDiscriminationCopiesFromPhases(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `copies` | `number` | count | the number of copies, a count | integer, at least 1 |
| `phases` | `number[]` | radian | eigenphases of the first gate's conjugate times the second gate | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.unitaryDiscriminationCopiesFromPhases(0.5, 3, PHASES));
console.log(m.f32.unitaryDiscriminationCopiesFromPhases(0.5, 3, PHASES));
```

```text
0.840819380011667
0.8408193588256836
```

- **Method:** Helstrom bound for unitary channels, with the phases repeated for the copies.

### copiesForPerfectDiscrimination

- **In plain words:** Counts the copies of a gate that you need to name the right gate with certainty. The gates come as eigenphases.
- **Call:** `m.f64.copiesForPerfectDiscrimination(phases)`. The `f32` form is `m.f32.copiesForPerfectDiscrimination(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phases` | `number[]` | radian | eigenphases of the first gate's conjugate times the second gate | finite numbers; length as in the meaning |

- **Result:** `number` (an integer count). The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.copiesForPerfectDiscrimination(PHASES));
console.log(m.f32.copiesForPerfectDiscrimination(PHASES));
```

```text
7
7
```

- **Method:** Smallest count of copies at which the phase spread reaches a half turn.

### pauliChannelDiscrimination

- **In plain words:** Finds the best chance to name the right one of two Pauli channels, with a first guess `prior`.
- **Call:** `m.f64.pauliChannelDiscrimination(prior, n, p_len, p, q)`. The `f32` form is `m.f32.pauliChannelDiscrimination(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `n` | `number` | count | the number of qubits, a count | integer, 1 to 4 |
| `p_len` | `number` | count | the number of entries of `p` | integer, the real length of `p` |
| `p` | `number[]` | see meaning | a weight or a probability list | finite numbers; length as in the meaning |
| `q` | `number[]` | see meaning | the second weight or probability list | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.pauliChannelDiscrimination(0.5, 1, 4, P1, P2));
console.log(m.f32.pauliChannelDiscrimination(0.5, 1, 4, P1, P2));
```

```text
0.55
0.550000011920929
```

- **Method:** Helstrom bound from the Pauli probability lists.

### depolarizingDiscrimination

- **In plain words:** Finds the best chance to name the right one of two depolarizing channels of size `d`, with a first guess `prior`.
- **Call:** `m.f64.depolarizingDiscrimination(prior, d, p, q)`. The `f32` form is `m.f32.depolarizingDiscrimination(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `d` | `number` | count | the system size, a count | integer 1 to 16 |
| `p` | `number` | none | a weight or a probability list | finite |
| `q` | `number` | none | the second weight or probability list | finite |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.depolarizingDiscrimination(0.5, 2, 0.1, 0.2));
console.log(m.f32.depolarizingDiscrimination(0.5, 2, 0.1, 0.2));
```

```text
0.5375
0.5374999642372131
```

- **Method:** Helstrom bound for depolarizing channels.

### qubitPtmDiscrimination

- **In plain words:** Finds the best chance to name the right one of two one-qubit channels given as Pauli transfer matrix entries, with a first guess `prior`.
- **Call:** `m.f64.qubitPtmDiscrimination(prior, a_len, a, b)`. The `f32` form is `m.f32.qubitPtmDiscrimination(...)` with the same arguments. It rounds each float argument to 32 bits and widens the result to 64 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `prior` | `number` | none | the first guess for the first channel or state, from 0 to 1 | 0 to 1 |
| `a_len` | `number` | count | the number of entries of `a` | integer, the real length of `a` |
| `a` | `number[]` | see meaning | the matrix or the entries | finite numbers; length as in the meaning |
| `b` | `number[]` | see meaning | the second entries | finite numbers; length as in the meaning |

- **Result:** `number`. The value, in the unit that the plain words give.
- **Errors:** `invalid_input` (kind 1) when an input has the wrong length, is not finite or is outside its limits; `prior` is outside 0 to 1. Correct the input that the error names (`input`). A wrong number of arguments gives `bad_call` (status 100).
- **Example:** this uses the shared values that are defined above.

```js
console.log(m.f64.qubitPtmDiscrimination(0.5, 3, PTM_A, PTM_B));
console.log(m.f32.qubitPtmDiscrimination(0.5, 3, PTM_A, PTM_B));
```

```text
0.5375
0.5374999642372131
```

- **Method:** Helstrom bound from the Pauli transfer entries.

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

## Number types

- `f64` calls the core in 64-bit floats. `f32` rounds each float argument to 32 bits, calls the core in 32 bits and widens the result to 64 bits.
- A value must be a finite number inside the limit of the function. A count is an integer from 0 to 16777216.
- A JavaScript `number` is a 64-bit float. An integer count is a `number` with an integer value.
- Use one instance for each thread.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-diamond/blob/main/docs/validation-report.json) covers 23 functions of the Rust crate, for `f32` and `f64`.
It compares them with numpy `float64` values and records the worst difference in `eps*scale` units.
Here `eps` is `2^-52` for `f64` and `2^-23` for `f32`.
The largest worst difference is 9.549 for `f64` and 7.634 for `f32`.
The largest limit of a function is 128 for `f64` and 64 for `f32`.
These limits apply to the test cases only, and are not general error guarantees.
The WebAssembly results have the same bits as the native results in the tests.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

- **@ricemath/diamond 0.1.1 for JavaScript and TypeScript (2026-12-12):**
  - First JavaScript release, on npm as `@ricemath/diamond`.
  - WebAssembly module (37 functions in `f64` and `f32`, plain C interface, no import) with a JavaScript wrapper and TypeScript types.
  - A Node example.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

The module ABI, the function table with the argument lists and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-diamond/blob/main/docs/wasm.md).
The wrapper `diamond.js` computes nothing: every number comes from the packaged `ricemath_diamond_wasm.wasm` file.
The tests compare these numbers with the native build with the same bits. The comparison bounds are `k*eps*scale`.
They check the test cases. They are not general error guarantees.
The state of the module is in one instance. Use one instance for each thread.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
