# Excel add-in

## Status

The Office.js add-in in `excel/` is private and nothing is published to AppSource or npm.
It calls the Rust crate through the WebAssembly wrapper. The XLL chain follows this Office.js chain.
There is no XLL in this add-in.

## Functions

All names use the namespace `DIAMOND`, for example `=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.2)`.
Only double precision (`f64`) is exposed. Arguments appear in Excel order below, which can differ
from Rust order. Counts and dimensions are dimensionless integers; `eps` is `2^-52`.
All numeric inputs must be finite unless a more restrictive range is stated.

A range is flattened in row-major order. Complex entries are interleaved real and imaginary numbers:
`{1,0,0,0;0,0,1,0}` represents the 2 by 2 identity. Choi matrices put the input index first:
row/column index `i*d_out+a`. Real slices contain one number per entry.
Array results spill into adjacent empty cells: complex outputs are interleaved columns, bounds are
one row `[lower, upper]`, and eigenvalues are ascending columns. `HERMITIAN_EIGEN` returns the
eigenvalues followed by row-major interleaved eigenvectors. No general SDP solver is used.
The distance functions return the full diamond distance, with no factor of one half.

| Excel name / id | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `DIAMOND.AVERAGE_GATE_FIDELITY` | `d`: System dimension, integer 1..4.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `average_gate_fidelity` |
| `DIAMOND.CHOI_FROM_KRAUS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`kraus`: Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries; row-major range with interleaved real and imaginary numbers. | `choi_from_kraus` |
| `DIAMOND.CHOI_OF_UNITARY` | `d`: Dimension, integer 1..16 with d*d at most 16.<br>`u`: Dimensionless finite unitary d*d complex entries, row-major range; interleaved real and imaginary numbers, unitarity tolerance 2^-12. | `choi_of_unitary` |
| `DIAMOND.CHOI_OUTPUT_TRACE` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range; interleaved real and imaginary numbers, Hermiticity not required. | `choi_output_trace` |
| `DIAMOND.COPIES_FOR_PERFECT_DISCRIMINATION` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `copies_for_perfect_discrimination` |
| `DIAMOND.DEPHASING_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: Finite dimensionless mixing weight; signed values accepted.<br>`q`: Finite dimensionless mixing weight; signed values accepted. | `dephasing_diamond` |
| `DIAMOND.DEPOLARIZING_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: Finite dimensionless mixing weight; signed values accepted.<br>`q`: Finite dimensionless mixing weight; signed values accepted. | `depolarizing_diamond` |
| `DIAMOND.DEPOLARIZING_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`d`: System dimension, integer 1..16.<br>`p`: Dimensionless finite mixing probability in [0,1].<br>`q`: Dimensionless finite mixing probability in [0,1]. | `depolarizing_discrimination` |
| `DIAMOND.DIAMOND_BOUNDS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. | `diamond_bounds` |
| `DIAMOND.DIAMOND_DISTANCE_BOUNDS` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j1`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range.<br>`j2`: Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. | `diamond_distance_bounds` |
| `DIAMOND.DIAMOND_LOWER_AT` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.<br>`sigma`: Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max&#124;lambda&#124;. | `diamond_lower_at` |
| `DIAMOND.DIAMOND_LOWER_PRODUCT` | `d_in`: Input dimension, integer 1..16; d_in*d_out at most 16.<br>`d_out`: Output dimension, integer 1..16.<br>`j`: Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range.<br>`ket`: Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12. | `diamond_lower_product` |
| `DIAMOND.HELSTROM_SUCCESS` | `d`: Dimension, integer 1..16.<br>`prior`: Dimensionless prior for rho, finite in [0,1].<br>`rho`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range.<br>`sigma`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. | `helstrom_success` |
| `DIAMOND.HERMITIAN_EIGEN` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `hermitian_eigen` |
| `DIAMOND.HERMITIAN_EIGENVALUES` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary numbers; only the lower triangle and real diagonal are used after validation. | `hermitian_eigenvalues` |
| `DIAMOND.OPERATOR_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `operator_norm` |
| `DIAMOND.PAULI_CHANNEL_DIAMOND` | `n`: Qubit count, integer 1..4.<br>`p`: 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant.<br>`q`: 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p. | `pauli_channel_diamond` |
| `DIAMOND.PAULI_CHANNEL_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`n`: Qubit count, integer 1..4.<br>`p`: Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant.<br>`q`: Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. | `pauli_channel_discrimination` |
| `DIAMOND.PAULI_DIAGONAL_DIAMOND` | `n`: Qubit count, integer 1..4.<br>`c`: 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant. | `pauli_diagonal_diamond` |
| `DIAMOND.PAULI_TRANSFER_MATRIX` | `n`: Qubit count, integer 1..2.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `pauli_transfer_matrix` |
| `DIAMOND.PAULI_TWIRL` | `n`: Qubit count, integer 1..2.<br>`j`: Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels. | `pauli_twirl` |
| `DIAMOND.PROCESS_FIDELITY` | `d`: System dimension, integer 1..4.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `process_fidelity` |
| `DIAMOND.PSD_SQRT` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max&#124;lambda&#124; fail. | `psd_sqrt` |
| `DIAMOND.QUBIT_PTM_DIAMOND` | `a`: Three finite dimensionless values in X,Y,Z order; positivity is not checked.<br>`b`: Three finite dimensionless values in X,Y,Z order; positivity is not checked. | `qubit_ptm_diamond` |
| `DIAMOND.QUBIT_PTM_DISCRIMINATION` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`a`: Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed.<br>`b`: Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. | `qubit_ptm_discrimination` |
| `DIAMOND.SCHATTEN_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range.<br>`p`: Dimensionless exponent, finite and at least 1. | `schatten_norm` |
| `DIAMOND.STATE_FIDELITY` | `d`: Dimension, integer 1..16.<br>`rho`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1.<br>`sigma`: Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. | `state_fidelity` |
| `DIAMOND.TRACE_NORM` | `d`: Dimension, integer 1..16.<br>`a`: Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. | `trace_norm` |
| `DIAMOND.UNITARITY` | `n`: Qubit count, integer 1..2.<br>`j`: Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. | `unitarity` |
| `DIAMOND.UNITARY_DIAMOND_COPIES_FROM_PHASES` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order.<br>`copies`: Positive integer channel-use count, 1..16777216 (wrapper limit). | `unitary_diamond_copies_from_phases` |
| `DIAMOND.UNITARY_DIAMOND_FROM_PHASES` | `phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `unitary_diamond_from_phases` |
| `DIAMOND.UNITARY_DIAMOND_QUBIT` | `u`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.<br>`v`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. | `unitary_diamond_qubit` |
| `DIAMOND.UNITARY_DISCRIMINATION_COPIES_FROM_PHASES` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`phases`: Range of 1..16 finite relative eigenphases in radians, any order.<br>`copies`: Positive integer channel-use count, 1..16777216 (wrapper limit). | `unitary_discrimination_copies_from_phases` |
| `DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`phases`: Range of 1..16 finite relative eigenphases in radians, any order. | `unitary_discrimination_from_phases` |
| `DIAMOND.UNITARY_DISCRIMINATION_QUBIT` | `prior`: Dimensionless finite prior in [0,1] for the first channel.<br>`u`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12.<br>`v`: Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. | `unitary_discrimination_qubit` |
| `DIAMOND.WEYL_CHANNEL_CHOI` | `d`: Dimension, integer 1..4.<br>`p`: d*d finite dimensionless weights in [0,1], Weyl index x*d+z. | `weyl_channel_choi` |
| `DIAMOND.WEYL_CHANNEL_DIAMOND` | `d`: Dimension, integer 1..16.<br>`p`: d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z.<br>`q`: d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. | `weyl_channel_diamond` |

For Hermitian inputs the core validates both triangles, then reads the lower triangle and real diagonal.
Hermiticity tolerance is `64*eps*m`, where `m` is the largest entry magnitude.
State and unitary checks use the tolerances stated above; physical preconditions marked as assumed
are the caller's responsibility. Signed mixing weights for distance functions do not imply physical
channels. Matrix norms have the units of the matrix; channel quantities and probabilities are dimensionless.

## Errors

| Condition | Excel cell | Hover message |
| --- | --- | --- |
| Core `invalid_input`, including dimension/range/shape validation | `#NUM!` | `input: reason` |
| Core `no_value`, such as an eigen iteration that did not converge | `#NUM!` | `input: reason` |
| Other `DiamondError`, including wrapper `bad_call` | `#VALUE!` | `input: reason` |

The hover message preserves the core field and reason, for example
`d: must be a finite integer in 1..16`. A wrapper error can have an empty input name.
The runtime also has a `#N/A` error-factory mapping, but the current function dispatch does not
select it. Errors outside `DiamondError` propagate; a WebAssembly trap is not a numeric error cell.
Excel itself can report host errors, such as an obstructed spill range.

## How it works

`excel/manifest.xml` declares the `DIAMOND` namespace and a shared runtime page,
`excel/src/functions.html`. That page loads Office.js and the compiled `register.js` module.
On `Office.onReady`, registration loads the adjacent wasm binary, calls `setEngine`, installs
`CustomFunctions.Error` conversion, and associates every id with its function.

`excel/generated/functions.json` is generated from the `@customfunction`, `@param` and return
annotations in `excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`.
Do not edit that generated file by hand. The runtime functions flatten ranges, infer lengths,
and call `wasm/js/diamond.js` using `f64`. The wrapper calls the wasm ABI, which runs the Rust
functions directly. The binding adds no numerical implementation and has no runtime npm dependency.
The Rust core uses `libm`, allocates no heap memory, and supports dimensions up to 16;
Choi calculations additionally require `d_in*d_out <= 16`.

## Build and sideload

Owner steps (not run by the gate as a sideload procedure):

1. Install Node 22 or later, Rust, and the wasm target once:
   `rustup target add wasm32-unknown-unknown`. Install the host tools listed below.
2. Build the module with `nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-diamond-wasm`.
   Copy `target/wasm32-unknown-unknown/release/ricemath_diamond_wasm.wasm` to
   `target/wasm/ricemath_diamond_wasm.wasm` (create `target/wasm/` if needed).
3. With the host tool bin directory on `PATH`, run
   `node excel/tools/addin.mjs build target/excel/dist`.
   This checks metadata and the manifest, compiles TypeScript and copies the runtime assets.
4. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, with a certificate
   trusted by the Excel host. The server must serve wasm with its correct MIME type.
   The manifest URLs such as `https://localhost:3000/excel/src/functions.html` are local placeholders;
   configure and validate actual hosting URLs before distribution. Keep the generated directory layout.
5. In an Excel host that supports custom functions and the shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. The upload UI depends on the host and organization policy.
   Enter one of the formulas below after the runtime loads.
6. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check
   with that tool installed separately. The gate performs only the repository's offline manifest check.

No publishing or online validation runs in the gate. Sideloading needs Excel, HTTPS and Office.js
network access; the Node tests below need none of these.

## Lint and tests

Install the host tools outside this checkout (owner setup, never part of the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix. `nice -n 10 tools/gate.sh` runs the declared project gate.
Its Excel steps are:

- Check generated metadata: `node excel/tools/addin.mjs functions-json --check`.
- Check strict, erasable TypeScript: `tsc -p excel/tsconfig.json --noEmit`, plus the Node test files
  with the gate's strict NodeNext options and host `@types/node`.
- Run `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests` and
  `prettier --config excel/package.json --check excel`.
- Check the local manifest: `node excel/tools/addin.mjs check-manifest`.
- Run every `excel/tests/*.test.ts` over the built module, with `node:test` and
  `node --experimental-strip-types --test excel/tests/*.test.ts`.
  The gate sets `RICEMATH_DIAMOND_WASM` to the wasm binary and `RICEMATH_DIAMOND_RESULTS` to
  the core fixture replay results. Tests check dispatch, error handling, fixture replay, metadata,
  registration, build assets, and this document and example without Excel.
- Build the sideload directory: `node excel/tools/addin.mjs build target/excel/dist`.

Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
The gate never installs npm packages. A successful full run ends with `GATE GREEN`.
The document tests compare each output line and name the first differing line; they also compare
this source block byte for byte and require a table row for every generated function id.

## Example

Run `node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_diamond_wasm.wasm`.
The first argument names the module. Results use 12 significant digits for display; computation remains
in double precision. Excel array constants here use commas for columns and semicolons for rows;
locales can require different separators. A multi-cell result is printed as comma-separated columns
and semicolon-separated rows. Error messages follow the cell code as they appear on hover.
The last formula deliberately supplies an incomplete complex entry to demonstrate `#VALUE!`.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) or error: hover message
=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.2) | 0.150000000000
=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0;1}) | 0.958851077208
=DIAMOND.TRACE_NORM(2,{1,0,0,0;0,0,-2,0}) | 3.00000000000
=DIAMOND.CHOI_OF_UNITARY(1,{1,0}) | 1.00000000000; 0.00000000000
=DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES(0.5,{0;1}) | 0.739712769302
=DIAMOND.TRACE_NORM(0,{1,0}) | #NUM!: d: must be a finite integer in 1..16
=DIAMOND.DIAMOND_DISTANCE_BOUNDS(1,1,{1},{0,0}) | #VALUE!: : 
```

```ts
/** Formula results from the same functions registered in Excel. */
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/diamond.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <ricemath_diamond_wasm.wasm>");
setEngine(await load(readFileSync(path)));

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((x: number): string => x.toPrecision(12)).join(", "),
            )
            .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Cell value (12 significant digits) or error: hover message");
cell("=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.2)", (): number =>
  functions.depolarizing_diamond(2, 0.1, 0.2),
);
cell("=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0;1})", (): number =>
  functions.unitary_diamond_from_phases([[0], [1]]),
);
cell("=DIAMOND.TRACE_NORM(2,{1,0,0,0;0,0,-2,0})", (): number =>
  functions.trace_norm(2, [
    [1, 0, 0, 0],
    [0, 0, -2, 0],
  ]),
);
cell("=DIAMOND.CHOI_OF_UNITARY(1,{1,0})", (): number[][] => functions.choi_of_unitary(1, [[1, 0]]));
cell("=DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES(0.5,{0;1})", (): number =>
  functions.unitary_discrimination_from_phases(0.5, [[0], [1]]),
);
cell("=DIAMOND.TRACE_NORM(0,{1,0})", (): number => functions.trace_norm(0, [[1, 0]]));
cell("=DIAMOND.DIAMOND_DISTANCE_BOUNDS(1,1,{1},{0,0})", (): number[][] =>
  functions.diamond_distance_bounds(1, 1, [[1]], [[0, 0]]),
);
```
