# DIAMOND, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

`DIAMOND` finds how different two quantum channels are. It gives a number that says how easily a test can tell two channels apart. A channel is a process that changes a small quantum system, such as a gate or a noisy wire. A small number means that the channels look alike. A large number means that a test can tell them apart almost every time. The functions work as ordinary Excel formulas, for example `=DIAMOND.DEPOLARIZING_DIAMOND(2, 0.1, 0.3)`.

## Install

Excel has two add-ins. Both are in this repository and in no store or package registry. Both give the same function names, `DIAMOND.<NAME>`. Load only one.

- **Office add-in (Office.js).** Works in Excel on the web, on Mac and on Windows. It needs a small web server on your machine for its runtime page. It also gives a hover message with the cause of an error. Choose it if you use Mac or Excel on the web, or if you want the messages.
- **XLL add-in.** Works in 64-bit Excel for Windows only. It needs no web server and it is faster on large sheets. It is not code-signed, so Windows can show a warning. Choose it for Windows desktop work. Its install steps and technical text are in [docs/excel-xll.md](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel-xll.md).

To install the Office add-in from a checkout (Node 22 or later and Rust are needed):

1. Build the module: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-diamond-wasm`, then copy the `.wasm` file to `target/wasm/`.
2. Run `node excel/tools/addin.mjs build target/excel/dist` and serve `target/excel/dist` as HTTPS on `localhost:3000`.
3. In Excel select **Insert > Add-ins > Upload My Add-in** and choose `target/excel/dist/excel/manifest.xml`.

The full steps are in the Technical notes below. There is no import line: type a formula that starts with `=DIAMOND.`.

## Quick start

A formula that gives a result:

```excel
=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.2)
```

```text
0.150000000000
```

A formula that shows an error. The cell shows `#NUM!`, and the hover message gives the cause:

```excel
=DIAMOND.TRACE_NORM(0,{1,0})
```

```text
#NUM!: d: must be a finite integer in 1..16
```

## Functions

All 37 functions are below. Click a name to go to its section. A range is read row by row. A complex number takes two cells: the real part, then the imaginary part. Array results spill into the empty cells next to the formula.

- [`average_gate_fidelity`](#average_gate_fidelity)
- [`choi_from_kraus`](#choi_from_kraus)
- [`choi_of_unitary`](#choi_of_unitary)
- [`choi_output_trace`](#choi_output_trace)
- [`copies_for_perfect_discrimination`](#copies_for_perfect_discrimination)
- [`dephasing_diamond`](#dephasing_diamond)
- [`depolarizing_diamond`](#depolarizing_diamond)
- [`depolarizing_discrimination`](#depolarizing_discrimination)
- [`diamond_bounds`](#diamond_bounds)
- [`diamond_distance_bounds`](#diamond_distance_bounds)
- [`diamond_lower_at`](#diamond_lower_at)
- [`diamond_lower_product`](#diamond_lower_product)
- [`helstrom_success`](#helstrom_success)
- [`hermitian_eigen`](#hermitian_eigen)
- [`hermitian_eigenvalues`](#hermitian_eigenvalues)
- [`operator_norm`](#operator_norm)
- [`pauli_channel_diamond`](#pauli_channel_diamond)
- [`pauli_channel_discrimination`](#pauli_channel_discrimination)
- [`pauli_diagonal_diamond`](#pauli_diagonal_diamond)
- [`pauli_transfer_matrix`](#pauli_transfer_matrix)
- [`pauli_twirl`](#pauli_twirl)
- [`process_fidelity`](#process_fidelity)
- [`psd_sqrt`](#psd_sqrt)
- [`qubit_ptm_diamond`](#qubit_ptm_diamond)
- [`qubit_ptm_discrimination`](#qubit_ptm_discrimination)
- [`schatten_norm`](#schatten_norm)
- [`state_fidelity`](#state_fidelity)
- [`trace_norm`](#trace_norm)
- [`unitarity`](#unitarity)
- [`unitary_diamond_copies_from_phases`](#unitary_diamond_copies_from_phases)
- [`unitary_diamond_from_phases`](#unitary_diamond_from_phases)
- [`unitary_diamond_qubit`](#unitary_diamond_qubit)
- [`unitary_discrimination_copies_from_phases`](#unitary_discrimination_copies_from_phases)
- [`unitary_discrimination_from_phases`](#unitary_discrimination_from_phases)
- [`unitary_discrimination_qubit`](#unitary_discrimination_qubit)
- [`weyl_channel_choi`](#weyl_channel_choi)
- [`weyl_channel_diamond`](#weyl_channel_diamond)

### `average_gate_fidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `=DIAMOND.AVERAGE_GATE_FIDELITY(d, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | System dimension, integer 1..4. |
  | `j` | range (a row, a column or a block) | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** Dimensionless average gate fidelity, assuming a trace-preserving channel. a number with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** `#NUM!` when `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.AVERAGE_GATE_FIDELITY(2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
```

```text
1.00000000000
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `choi_from_kraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `=DIAMOND.CHOI_FROM_KRAUS(d_in, d_out, kraus)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `kraus` | range (a row, a column or a block) | none | Dimensionless finite complex operators, nonempty blocks of d_out*d_in entries; row-major range with interleaved real and imaginary numbers. |

- **Result:** Dimensionless Choi entries as an interleaved real/imaginary column, input first. the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** `#NUM!` when `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.CHOI_FROM_KRAUS(2,2,{1,0,0,0,0,0,1,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `choi_of_unitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `=DIAMOND.CHOI_OF_UNITARY(d, u)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16 with d*d at most 16. |
  | `u` | range (a row, a column or a block) | none | Dimensionless finite unitary d*d complex entries, row-major range; interleaved real and imaginary numbers, unitarity tolerance 2^-12. |

- **Result:** Dimensionless Choi entries as an interleaved real/imaginary column, input first. the Choi matrix in `out`, with no scaling. Its trace is `d`.
- **Errors:** `#NUM!` when `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.CHOI_OF_UNITARY(2,{1,0,0,0,0,0,-1,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; -1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** the Kraus form with one block, `u`.

### `choi_output_trace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `=DIAMOND.CHOI_OUTPUT_TRACE(d_in, d_out, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `j` | range (a row, a column or a block) | none | Dimensionless finite (d_in*d_out)^2 complex entries, input-first row-major range; interleaved real and imaginary numbers, Hermiticity not required. |

- **Result:** Dimensionless d_in*d_in partial trace as an interleaved real/imaginary column. a `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** `#NUM!` when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.CHOI_OUTPUT_TRACE(2,2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** adds the entries of `j` that have the same output index.

### `copies_for_perfect_discrimination`

- **In plain words:** Positive integer channel-use count, at most 4294967295; #NUM! if none exists within that range.
- **Call:** `=DIAMOND.COPIES_FOR_PERFECT_DISCRIMINATION(phases)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | range (a row, a column or a block) | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** Positive integer channel-use count, at most 4294967295; #NUM! if none exists within that range.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.COPIES_FOR_PERFECT_DISCRIMINATION({0,1})
```

```text
4.00000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `dephasing_diamond`

- **In plain words:** Full dimensionless diamond distance.
- **Call:** `=DIAMOND.DEPHASING_DIAMOND(d, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `p` | one cell | none | Finite dimensionless mixing weight; signed values accepted. |
  | `q` | one cell | none | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** Full dimensionless diamond distance.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DEPHASING_DIAMOND(2,0.1,0.3)
```

```text
0.200000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `depolarizing_diamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `=DIAMOND.DEPOLARIZING_DIAMOND(d, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `p` | one cell | none | Finite dimensionless mixing weight; signed values accepted. |
  | `q` | one cell | none | Finite dimensionless mixing weight; signed values accepted. |

- **Result:** Full dimensionless diamond distance. the diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; or `p` or `q` is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DEPOLARIZING_DIAMOND(2,0.1,0.3)
```

```text
0.300000000000
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `depolarizing_discrimination`

- **In plain words:** Dimensionless success probability in [0,1].
- **Call:** `=DIAMOND.DEPOLARIZING_DISCRIMINATION(prior, d, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `d` | one cell | count | System dimension, integer 1..16. |
  | `p` | one cell | none | Dimensionless finite mixing probability in [0,1]. |
  | `q` | one cell | none | Dimensionless finite mixing probability in [0,1]. |

- **Result:** Dimensionless success probability in [0,1].
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DEPOLARIZING_DISCRIMINATION(0.5,2,0.1,0.3)
```

```text
0.575000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `diamond_bounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `=DIAMOND.DIAMOND_BOUNDS(d_in, d_out, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `j` | range (a row, a column or a block) | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** Dimensionless one-row array [lower, upper]. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.
- **Errors:** `#NUM!` when `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DIAMOND_BOUNDS(2,2,{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0})
```

```text
1.00000000000, 1.00000000000
```

- **Method:** the lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `diamond_distance_bounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `=DIAMOND.DIAMOND_DISTANCE_BOUNDS(d_in, d_out, j1, j2)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `j1` | range (a row, a column or a block) | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |
  | `j2` | range (a row, a column or a block) | none | Finite Hermitian (d_in*d_out)^2 complex entries, input-first interleaved range. |

- **Result:** Dimensionless one-row array [lower, upper]. a `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.
- **Errors:** `#NUM!` when `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DIAMOND_DISTANCE_BOUNDS(2,2,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0},{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0})
```

```text
2.00000000000, 2.00000000000
```

- **Method:** the bounds of `diamond_bounds` for the difference `j1 - j2`.

### `diamond_lower_at`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `=DIAMOND.DIAMOND_LOWER_AT(d_in, d_out, j, sigma)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `j` | range (a row, a column or a block) | none | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
  | `sigma` | range (a row, a column or a block) | none | Dimensionless d_in^2 finite Hermitian complex entries, interleaved range; trace 1 within 2^-12, eigenvalues at least -8*d_in*eps*max&#124;lambda&#124;. |

- **Result:** Nonnegative lower bound, dimensionless for channel differences. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `#NUM!` when a size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DIAMOND_LOWER_AT(2,2,{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
1.00000000000
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `diamond_lower_product`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `=DIAMOND.DIAMOND_LOWER_PRODUCT(d_in, d_out, j, ket)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d_in` | one cell | count | Input dimension, integer 1..16; d_in*d_out at most 16. |
  | `d_out` | one cell | count | Output dimension, integer 1..16. |
  | `j` | range (a row, a column or a block) | none | Finite Hermitian (d_in*d_out)^2 complex Choi entries, input-first row-major interleaved real/imaginary range. |
  | `ket` | range (a row, a column or a block) | none | Dimensionless d_in finite complex entries, interleaved range; squared norm 1 within 2^-12. |

- **Result:** Nonnegative lower bound, dimensionless for channel differences. one number with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `#NUM!` when a size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.DIAMOND_LOWER_PRODUCT(2,2,{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0},{1,0,0,0})
```

```text
1.00000000000
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### `helstrom_success`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `=DIAMOND.HELSTROM_SUCCESS(d, prior, rho, sigma)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `prior` | one cell | none | Dimensionless prior for rho, finite in [0,1]. |
  | `rho` | range (a row, a column or a block) | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |
  | `sigma` | range (a row, a column or a block) | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. |

- **Result:** Dimensionless success probability; state normalization and positivity are assumed. the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.HELSTROM_SUCCESS(2,0.5,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.750000000000
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `hermitian_eigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `=DIAMOND.HERMITIAN_EIGEN(d, a)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** Column: d ascending values in units of a, then dimensionless row-major interleaved vectors. the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.HERMITIAN_EIGEN(2,{1,0,0,0,0,0,3,0})
```

```text
1.00000000000; 3.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `hermitian_eigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `=DIAMOND.HERMITIAN_EIGENVALUES(d, a)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major range of interleaved real and imaginary numbers; only the lower triangle and real diagonal are used after validation. |

- **Result:** Ascending eigenvalues as a column, in the units of a; negative values retained. the eigenvalues in `values`, in rising order, in the unit of `a`.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.HERMITIAN_EIGENVALUES(2,{1,0,0,0,0,0,3,0})
```

```text
1.00000000000; 3.00000000000
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `operator_norm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `=DIAMOND.OPERATOR_NORM(d, a)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** Nonnegative norm in units of a. one number, 0 or more, in the unit of `a`.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.OPERATOR_NORM(2,{1,0,0,0,0,0,3,0})
```

```text
3.00000000000
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `pauli_channel_diamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `=DIAMOND.PAULI_CHANNEL_DIAMOND(n, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | one cell | count | Qubit count, integer 1..4. |
  | `p` | range (a row, a column or a block) | none | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Base-4 I,X,Y,Z; first qubit most significant. |
  | `q` | range (a row, a column or a block) | none | 4^n Dimensionless probabilities in [0,1]; normalized sum is a precondition. Same Pauli order as p. |

- **Result:** Full dimensionless diamond distance. the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:** `#NUM!` when `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PAULI_CHANNEL_DIAMOND(1,{1,0,0,0},{0.5,0.5,0,0})
```

```text
1.00000000000
```

- **Method:** sums the absolute differences of the probabilities.

### `pauli_channel_discrimination`

- **In plain words:** Dimensionless success probability in [0,1].
- **Call:** `=DIAMOND.PAULI_CHANNEL_DISCRIMINATION(prior, n, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `n` | one cell | count | Qubit count, integer 1..4. |
  | `p` | range (a row, a column or a block) | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |
  | `q` | range (a row, a column or a block) | none | Range of 4^n dimensionless probabilities in [0,1], normalized sum assumed; base-4 I,X,Y,Z, first qubit most significant. |

- **Result:** Dimensionless success probability in [0,1].
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PAULI_CHANNEL_DISCRIMINATION(0.5,1,{1,0,0,0},{0.5,0.5,0,0})
```

```text
0.750000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `pauli_diagonal_diamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `=DIAMOND.PAULI_DIAGONAL_DIAMOND(n, c)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | one cell | count | Qubit count, integer 1..4. |
  | `c` | range (a row, a column or a block) | none | 4^n finite dimensionless signed coefficients, base-4 I,X,Y,Z; first qubit most significant. |

- **Result:** Dimensionless diamond norm. the sum of the absolute values of the weights, with no unit.
- **Errors:** `#NUM!` when `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PAULI_DIAGONAL_DIAMOND(1,{1,0.9,0.9,0.8})
```

```text
3.60000000000
```

- **Method:** sums the absolute values of the weights.

### `pauli_transfer_matrix`

- **In plain words:** Dimensionless row-major column of 16^n entries, base-4 I,X,Y,Z with first qubit most significant.
- **Call:** `=DIAMOND.PAULI_TRANSFER_MATRIX(n, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | one cell | count | Qubit count, integer 1..2. |
  | `j` | range (a row, a column or a block) | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** Dimensionless row-major column of 16^n entries, base-4 I,X,Y,Z with first qubit most significant.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PAULI_TRANSFER_MATRIX(1,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
```

```text
1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `pauli_twirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `=DIAMOND.PAULI_TWIRL(n, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | one cell | count | Qubit count, integer 1..2. |
  | `j` | range (a row, a column or a block) | none | Finite Hermitian 16^n complex entries, input-first interleaved range; trace 2^n for channels. |

- **Result:** Dimensionless probability column in base-4 I,X,Y,Z order, first qubit most significant. the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** `#NUM!` when `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PAULI_TWIRL(1,{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0})
```

```text
0.00000000000; 0.00000000000; 0.00000000000; 1.00000000000
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `process_fidelity`

- **In plain words:** Dimensionless process fidelity; positivity and trace preservation are assumed.
- **Call:** `=DIAMOND.PROCESS_FIDELITY(d, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | System dimension, integer 1..4. |
  | `j` | range (a row, a column or a block) | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** Dimensionless process fidelity; positivity and trace preservation are assumed.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PROCESS_FIDELITY(2,{1,0,0,0,0,0,-1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,-1,0,0,0,0,0,1,0})
```

```text
0.00000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `psd_sqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `=DIAMOND.PSD_SQRT(d, a)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. Eigenvalues below -8*d*eps*max&#124;lambda&#124; fail. |

- **Result:** Interleaved complex column in square-root units of a. the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.PSD_SQRT(2,{4,0,0,0,0,0,9,0})
```

```text
2.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 0.00000000000; 3.00000000000; 0.00000000000
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `qubit_ptm_diamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `=DIAMOND.QUBIT_PTM_DIAMOND(a, b)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `a` | range (a row, a column or a block) | none | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |
  | `b` | range (a row, a column or a block) | none | Three finite dimensionless values in X,Y,Z order; positivity is not checked. |

- **Result:** Full dimensionless diamond distance. the diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** `#NUM!` when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.QUBIT_PTM_DIAMOND({0.9,0.9,0.8},{1,1,1})
```

```text
0.200000000000
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `qubit_ptm_discrimination`

- **In plain words:** Dimensionless success probability in [0,1].
- **Call:** `=DIAMOND.QUBIT_PTM_DISCRIMINATION(prior, a, b)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `a` | range (a row, a column or a block) | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |
  | `b` | range (a row, a column or a block) | none | Three finite dimensionless diagonal values in X,Y,Z order; complete positivity is assumed. |

- **Result:** Dimensionless success probability in [0,1].
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.QUBIT_PTM_DISCRIMINATION(0.5,{0.9,0.9,0.8},{1,1,1})
```

```text
0.550000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `schatten_norm`

- **In plain words:** Nonnegative norm in units of a.
- **Call:** `=DIAMOND.SCHATTEN_NORM(d, a, p)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |
  | `p` | one cell | none | Dimensionless exponent, finite and at least 1. |

- **Result:** Nonnegative norm in units of a.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.SCHATTEN_NORM(2,{1,0,0,0,0,0,3,0},2)
```

```text
3.16227766017
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `state_fidelity`

- **In plain words:** Dimensionless squared fidelity in [0,1] up to rounding, without clamping.
- **Call:** `=DIAMOND.STATE_FIDELITY(d, rho, sigma)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `rho` | range (a row, a column or a block) | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |
  | `sigma` | range (a row, a column or a block) | none | Finite Hermitian d*d dimensionless complex entries, row-major interleaved range. Positive semidefinite; trace within 1/4096 of 1. |

- **Result:** Dimensionless squared fidelity in [0,1] up to rounding, without clamping.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.STATE_FIDELITY(2,{1,0,0,0,0,0,0,0},{0.5,0,0,0,0,0,0.5,0})
```

```text
0.500000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `trace_norm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `=DIAMOND.TRACE_NORM(d, a)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `a` | range (a row, a column or a block) | unit of the matrix | Finite Hermitian d*d complex entries, row-major interleaved real/imaginary range. |

- **Result:** Nonnegative norm in units of a. one number, 0 or more, in the unit of `a`.
- **Errors:** `#NUM!` when `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.TRACE_NORM(2,{1,0,0,0,0,0,3,0})
```

```text
4.00000000000
```

- **Method:** sums the absolute values of the eigenvalues.

### `unitarity`

- **In plain words:** Dimensionless unitarity, assuming a trace-preserving channel.
- **Call:** `=DIAMOND.UNITARITY(n, j)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | one cell | count | Qubit count, integer 1..2. |
  | `j` | range (a row, a column or a block) | none | Dimensionless finite Hermitian d^4 complex entries, input-first row-major interleaved real/imaginary range; d=2^n for qubits. Channel trace is d; positivity and trace preservation are assumed. |

- **Result:** Dimensionless unitarity, assuming a trace-preserving channel.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARITY(1,{1,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,1,0})
```

```text
1.00000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_diamond_copies_from_phases`

- **In plain words:** Full dimensionless diamond distance in [0,2].
- **Call:** `=DIAMOND.UNITARY_DIAMOND_COPIES_FROM_PHASES(phases, copies)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | range (a row, a column or a block) | radians | Range of 1..16 finite relative eigenphases in radians, any order. |
  | `copies` | one cell | count | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** Full dimensionless diamond distance in [0,2].
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DIAMOND_COPIES_FROM_PHASES({0,1},3)
```

```text
1.99498997321
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_diamond_from_phases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `=DIAMOND.UNITARY_DIAMOND_FROM_PHASES(phases)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `phases` | range (a row, a column or a block) | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** Full dimensionless diamond distance in [0,2]. the diamond distance, a number from 0 to 2, with no unit.
- **Errors:** `#NUM!` when `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0,1})
```

```text
0.958851077208
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `unitary_diamond_qubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `=DIAMOND.UNITARY_DIAMOND_QUBIT(u, v)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `u` | range (a row, a column or a block) | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
  | `v` | range (a row, a column or a block) | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** Full dimensionless diamond distance in [0,2]. the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** `#NUM!` when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DIAMOND_QUBIT({1,0,0,0,0,0,1,0},{1,0,0,0,0,0,-1,0})
```

```text
2.00000000000
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `unitary_discrimination_copies_from_phases`

- **In plain words:** Dimensionless success probability in [0,1].
- **Call:** `=DIAMOND.UNITARY_DISCRIMINATION_COPIES_FROM_PHASES(prior, phases, copies)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `phases` | range (a row, a column or a block) | radians | Range of 1..16 finite relative eigenphases in radians, any order. |
  | `copies` | one cell | count | Positive integer channel-use count, 1..16777216 (wrapper limit). |

- **Result:** Dimensionless success probability in [0,1].
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DISCRIMINATION_COPIES_FROM_PHASES(0.5,{0,1},3)
```

```text
0.998747493302
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `unitary_discrimination_from_phases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `=DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES(prior, phases)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `phases` | range (a row, a column or a block) | radians | Range of 1..16 finite relative eigenphases in radians, any order. |

- **Result:** Dimensionless success probability in [0,1]. the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** `#NUM!` when `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DISCRIMINATION_FROM_PHASES(0.5,{0,1})
```

```text
0.739712769302
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `unitary_discrimination_qubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `=DIAMOND.UNITARY_DISCRIMINATION_QUBIT(prior, u, v)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `prior` | one cell | none | Dimensionless finite prior in [0,1] for the first channel. |
  | `u` | range (a row, a column or a block) | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |
  | `v` | range (a row, a column or a block) | none | Four finite dimensionless complex entries, row-major interleaved real/imaginary range; unitary within 2^-12. |

- **Result:** Dimensionless success probability in [0,1]. the best success probability, from 0 to 1.
- **Errors:** `#NUM!` when `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.UNITARY_DISCRIMINATION_QUBIT(0.5,{1,0,0,0,0,0,1,0},{1,0,0,0,0,0,-1,0})
```

```text
1.00000000000
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `weyl_channel_choi`

- **In plain words:** Dimensionless d^4 complex entries as an interleaved column.
- **Call:** `=DIAMOND.WEYL_CHANNEL_CHOI(d, p)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..4. |
  | `p` | range (a row, a column or a block) | none | d*d finite dimensionless weights in [0,1], Weyl index x*d+z. |

- **Result:** Dimensionless d^4 complex entries as an interleaved column.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.WEYL_CHANNEL_CHOI(1,{1})
```

```text
1.00000000000; 0.00000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.

### `weyl_channel_diamond`

- **In plain words:** Full dimensionless diamond distance.
- **Call:** `=DIAMOND.WEYL_CHANNEL_DIAMOND(d, p, q)`
- **Inputs:**

  | Name | Cell or range | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `d` | one cell | count | Dimension, integer 1..16. |
  | `p` | range (a row, a column or a block) | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |
  | `q` | range (a row, a column or a block) | none | d*d Dimensionless probabilities in [0,1]; normalized sum is a precondition. Weyl index x*d+z. |

- **Result:** Full dimensionless diamond distance.
- **Errors:** `#NUM!` when an input is outside the limits of the Inputs table, a range has the wrong number of entries, or a number is not finite. Correct the input. `#VALUE!` when a cell in a range is not a number.

- **Example:**

```excel
=DIAMOND.WEYL_CHANNEL_DIAMOND(2,{0.7,0.1,0.1,0.1},{0.4,0.2,0.2,0.2})
```

```text
0.600000000000
```

- **Method:** the quantity of the Result line, computed by the Rust function of the same name.


## Errors

| Cell shows | Cause | What to do |
| --- | --- | --- |
| `#NUM!` | A dimension, a count or a number is outside its limits, a range has the wrong size, or a calculation did not finish. | Read the hover message (Office add-in). Fix the input named in it. |
| `#VALUE!` | A cell in a range is not a number, or the call is wrong in another way. | Put numbers in all cells of the range. |

The Office add-in shows the field and the reason on hover, for example `d: must be a finite integer in 1..16`. The XLL shows only the code. A spill error (`#SPILL!`) comes from Excel when the cells next to the formula are not empty.

## Number types

- Every function works in double precision. Single precision is not available in Excel.
- Dimensions, qubit counts and copy counts must be whole numbers. A fraction gives `#NUM!`.
- All numbers must be finite.

## Accuracy

The Excel formulas call the same compiled code as the other languages. Each result is compared with the result of the Rust library for the same input, and the largest difference in these tests is 0 bits. The Rust page of the library gives the comparison with independent calculations.

## Release notes

- **Not in a package registry.** The Excel interface is in this repository only. Build it from a checkout.
- **Version 0.1.1** is the version that the interface reports. Newest first: this page now has a section for each function.
- The Rust crate has releases 0.1.0 (2026-12-07) and 0.1.1 (2026-12-08) on crates.io. They have no Excel part.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

## Status

The Office.js add-in in `excel/` is private and nothing is published to AppSource or npm.
It calls the Rust crate through the WebAssembly wrapper. The XLL chain follows this Office.js chain.
There is no XLL in this add-in.

## Function table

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

## Error table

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


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
