# diamond, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time. A quantum computer maker uses it to ask: "How far is my real gate from the perfect gate?" The library also tells you the best chance to guess which of two machines you hold. For example, a perfect "do nothing" gate and a gate that flips the system are far apart: the library gives the largest distance, 2. You can use the library from several languages. It needs no other library and no memory allocation.

Package `diamond` is the Go form of the library. It has 37 functions for `float32` and `float64`. It is pure Go, needs no cgo and needs no module other than the Go standard library.

## Install

- Go version: 1.24 or later.
- Platforms: all platforms that Go supports. The package is built and vetted for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Module path: `ricemath.com/diamond`. Import line: `import diamond "ricemath.com/diamond"`.
- Release status: the Go package is not released. `go get` does not work yet. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-diamond.git
cd ricemath-diamond/go
go build ./...
go test ./...
```

To use the checkout in your own module, point your module at the folder:

```sh
go mod edit -require=ricemath.com/diamond@v0.0.0 -replace=ricemath.com/diamond=/path/to/ricemath-diamond/go
```

## Quick start

The first program gets a result. The second program shows an error.

```go
package main

import (
	"fmt"

	diamond "ricemath.com/diamond"
)

func main() {
	kraus := []diamond.Complex[float64]{
		{Re: -0.07513857632875443, Im: 0.15907873213291168},
		{Re: -0.7200555205345154, Im: 0.6712437868118286},
	}
	out := make([]diamond.Complex[float64], 4)
	if err := diamond.ChoiFromKraus(1, 2, kraus, out); err != nil {
		panic(err)
	}
	for i, z := range out {
		fmt.Printf("J[%d]: %.10g %.10g\n", i, z.Re, z.Im)
	}
}
```

```text
J[0]: 0.03095184867 0
J[1]: 0.1608845572 -0.06410921676
J[2]: 0.1608845572 0.06410921676
J[3]: 0.969048174 0
```

```go
package main

import (
	"errors"
	"fmt"

	diamond "ricemath.com/diamond"
)

func main() {
	err := diamond.HermitianEigenvalues[float64](0, nil, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, diamond.ErrInvalidInput))
	var input *diamond.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: d; reason: must be in 1 ..= MAX_DIM
error: invalid input d: must be in 1 ..= MAX_DIM
```

## Functions

Each example below is the body of `main`. It needs `import "fmt"` and `import diamond "ricemath.com/diamond"`. Matrices are row-major slices of `diamond.Complex[T]`. The caller supplies the output slices.

| Function | What it does |
|---|---|
| [`ChoiFromKraus`](#choifromkraus) | Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. |
| [`ChoiOfUnitary`](#choiofunitary) | Gives the Choi matrix of one perfect gate. |
| [`ChoiOutputTrace`](#choioutputtrace) | Sums out the output part of a Choi matrix. |
| [`NewDiamondBounds`](#newdiamondbounds) | Gives a lower and an upper limit for the diamond norm of one map. |
| [`DistanceBounds`](#distancebounds) | Gives a lower and an upper limit for how far apart two channels are. |
| [`LowerAt`](#lowerat) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. |
| [`LowerProduct`](#lowerproduct) | Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. |
| [`HermitianEigenvalues`](#hermitianeigenvalues) | Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. |
| [`HermitianEigen`](#hermitianeigen) | Finds the eigenvalues of a matrix and also the direction that goes with each one. |
| [`PsdSqrt`](#psdsqrt) | Finds the square root of a matrix that has no negative eigenvalue. |
| [`TraceNorm`](#tracenorm) | Gives the total size of a matrix: it adds the absolute values of all eigenvalues. |
| [`OperatorNorm`](#operatornorm) | Gives the largest size that a matrix can stretch anything by. |
| [`SchattenNorm`](#schattennorm) | Gives one size number of a matrix. |
| [`StateFidelity`](#statefidelity) | Tells you how close two quantum states are. |
| [`PauliDiagonalDiamond`](#paulidiagonaldiamond) | Gives the exact diamond norm of a channel built from Pauli operations with weights. |
| [`PauliChannelDiamond`](#paulichanneldiamond) | Tells you how far apart two Pauli channels are. |
| [`QubitPtmDiamond`](#qubitptmdiamond) | Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. |
| [`DepolarizingDiamond`](#depolarizingdiamond) | Tells you how far apart two depolarizing channels are. |
| [`WeylChannelDiamond`](#weylchanneldiamond) | Tells you how far apart two Weyl channels are. |
| [`DephasingDiamond`](#dephasingdiamond) | Tells you how far apart two dephasing channels are. |
| [`WeylChannelChoi`](#weylchannelchoi) | Builds the Choi matrix of a Weyl channel from its probabilities. |
| [`PauliTwirl`](#paulitwirl) | Turns a channel into the Pauli channel that has the same average error. |
| [`AverageGateFidelity`](#averagegatefidelity) | Tells you how close a channel is to doing nothing, on average over all input states. |
| [`PauliTransferMatrix`](#paulitransfermatrix) | Writes a channel as a table of real numbers that shows how it changes each Pauli operation. |
| [`ProcessFidelity`](#processfidelity) | Tells you how close a channel is to doing nothing, for an input that is entangled with a copy of itself. |
| [`Unitarity`](#unitarity) | Tells you how much of a channel is a perfect, reversible change. |
| [`UnitaryDiamondFromPhases`](#unitarydiamondfromphases) | Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". |
| [`UnitaryDiamondQubit`](#unitarydiamondqubit) | Tells you how far apart two one-qubit gates are, from their matrices. |
| [`UnitaryDiamondCopiesFromPhases`](#unitarydiamondcopiesfromphases) | Tells you how far apart two unitary gates are when you may use the gate `copies` times in a row. |
| [`CopiesForPerfectDiscrimination`](#copiesforperfectdiscrimination) | Tells you how many uses of two unitary gates you need to tell them apart with no error. |
| [`HelstromSuccess`](#helstromsuccess) | Tells you the best chance to name the right state when you hold one of two known states. |
| [`UnitaryDiscriminationFromPhases`](#unitarydiscriminationfromphases) | Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". |
| [`UnitaryDiscriminationQubit`](#unitarydiscriminationqubit) | Tells you the best chance to guess which of two one-qubit gates you hold. |
| [`UnitaryDiscriminationCopiesFromPhases`](#unitarydiscriminationcopiesfromphases) | Tells you the best chance to name the right unitary gate when you hold one of two known gates and may use the gate `copies` times in a row. |
| [`PauliChannelDiscrimination`](#paulichanneldiscrimination) | Tells you the best chance to name the right Pauli channel when you hold one of two known ones. |
| [`DepolarizingDiscrimination`](#depolarizingdiscrimination) | Tells you the best chance to name the right depolarizing channel when you hold one of two known ones. |
| [`QubitPtmDiscrimination`](#qubitptmdiscrimination) | Tells you the best chance to name the right qubit channel when you hold one of two known ones. |


### `ChoiFromKraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.

- **Call:** `ChoiFromKraus[T Float](dIn, dOut int, kraus, out []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `ChoiFromKraus[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `kraus` | `[]diamond.Complex[T]` | none | one or more blocks | Each of `d_out` rows and `d_in` columns, row by row, as complex numbers that are finite. |
| `out` | `[]diamond.Complex[T]` | none | room for at least `(d_in * d_out)^2` complex numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `kraus` is empty, has a length that is not a whole number of blocks, or has a number that is not finite; or `out` is too short. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
kraus := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
out := make([]diamond.Complex[float64], 16)
err := diamond.ChoiFromKraus(2, 2, kraus, out)
if err != nil {
	panic(err)
}
for i, z := range out {
	if z.Re != 0 || z.Im != 0 {
		fmt.Printf("out[%d] %.6g %.6g\n", i, z.Re, z.Im)
	}
}
```

```text
out[0] 1 0
out[3] 1 0
out[12] 1 0
out[15] 1 0
```

- **Method:** Adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `ChoiOfUnitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.

- **Call:** `ChoiOfUnitary[T Float](d int, u, out []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `ChoiOfUnitary[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the gate size | A count from 1 to 16, with `d * d` at most 16. |
| `u` | `[]diamond.Complex[T]` | none | the unitary, `d * d` complex numbers, row by row, all finite. | Each entry of `u` times its conjugate transpose, less the identity, must be within 2^-12 (about 0.000244). |
| `out` | `[]diamond.Complex[T]` | none | room for at least `d^4` complex numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The Choi matrix in `out`, with no scaling. Its trace is `d`.

- **Errors:** `d` is out of range, or `d * d` is more than 16; `u` has the wrong length, has a number that is not finite or is not unitary; or `out` is too short. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
u := []diamond.Complex[float64]{{Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}}
out := make([]diamond.Complex[float64], 16)
err := diamond.ChoiOfUnitary(2, u, out)
if err != nil {
	panic(err)
}
for i, z := range out {
	if z.Re != 0 || z.Im != 0 {
		fmt.Printf("out[%d] %.6g %.6g\n", i, z.Re, z.Im)
	}
}
```

```text
out[5] 1 0
out[6] 1 0
out[9] 1 0
out[10] 1 0
```

- **Method:** The Kraus form with one block, `u`.

### `ChoiOutputTrace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.

- **Call:** `ChoiOutputTrace[T Float](dIn, dOut int, j, out []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `ChoiOutputTrace[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix | `(d_in * d_out)^2` complex numbers that are finite, row by row. |
| `out` | `[]diamond.Complex[T]` | none | room for at least `d_in * d_in` complex numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. A `d_in` by `d_in` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length or a number that is not finite; or `out` is too short. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
out := make([]diamond.Complex[float64], 4)
err := diamond.ChoiOutputTrace(2, 2, j, out)
if err != nil {
	panic(err)
}
for i, z := range out {
	if z.Re != 0 || z.Im != 0 {
		fmt.Printf("out[%d] %.6g %.6g\n", i, z.Re, z.Im)
	}
}
```

```text
out[0] 1 0
out[3] 1 0
```

- **Method:** Adds the entries of `j` that have the same output index.


### `NewDiamondBounds`

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.

- **Call:** `NewDiamondBounds[T Float](dIn, dOut int, j []Complex[T]) (Bounds[T], error)`. Single precision: use `float32` data or the type argument, for example `NewDiamondBounds[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | `(d_in * d_out)^2` complex numbers, Hermitian, row by row. |

- **Result:** Type `(diamond.Bounds[T], error)`. The struct has the fields `Lower` and `Upper`, both of type `T`, in the unit of the result. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. The two numbers can differ.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}}
result, err := diamond.NewDiamondBounds(2, 2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", result.Lower, result.Upper)
```

```text
1 1
```

- **Method:** The lower limit is the trace norm of `j` over `d_in`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `DistanceBounds`

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.

- **Call:** `DistanceBounds[T Float](dIn, dOut int, j1, j2 []Complex[T]) (Bounds[T], error)`. Single precision: use `float32` data or the type argument, for example `DistanceBounds[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j1` | `[]diamond.Complex[T]` | none | the first Choi matrix with no scaling | Hermitian, `(d_in * d_out)^2` complex numbers. |
| `j2` | `[]diamond.Complex[T]` | none | the second Choi matrix | In the same form. |

- **Result:** Type `(diamond.Bounds[T], error)`. The struct has the fields `Lower` and `Upper`, both of type `T`, in the unit of the result. A `DiamondBounds` value with a `lower` and an `upper` number, with no unit. Equal inputs give 0 and 0.

- **Errors:** `d_in` or `d_out` is out of range, or the product is more than 16; `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
j1 := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
j2 := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
result, err := diamond.DistanceBounds(2, 2, j1, j2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", result.Lower, result.Upper)
```

```text
1 1
```

- **Method:** The bounds of `diamond_bounds` for the difference `j1 - j2`.

### `LowerAt`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.

- **Call:** `LowerAt[T Float](dIn, dOut int, j, sigma []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `LowerAt[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | `[]diamond.Complex[T]` | none | the Hermitian Choi matrix of the difference | `(d_in * d_out)^2` complex numbers. |
| `sigma` | `[]diamond.Complex[T]` | none | the input state | `d_in * d_in` complex numbers, Hermitian, with trace 1 within 2^-12 and no negative eigenvalue. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. One number with no unit. It is a lower limit; it can be below the true value.

- **Errors:** A size is out of range; `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; the trace of `sigma` is not 1 within 2^-12; `sigma` has a clearly negative eigenvalue; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}}
sigma := []diamond.Complex[float64]{{Re: 0.5, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0.5, Im: 0}}
result, err := diamond.LowerAt(2, 2, j, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1
```

- **Method:** Takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `LowerProduct`

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.

- **Call:** `LowerProduct[T Float](dIn, dOut int, j, ket []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `LowerProduct[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | the input size | A count from 1 to 16. |
| `dOut` | `int` | count | the output size, a count from 1 to 16. | The product `d_in * d_out` is at most 16. |
| `j` | `[]diamond.Complex[T]` | none | the Hermitian Choi matrix of the difference | `(d_in * d_out)^2` complex numbers. |
| `ket` | `[]diamond.Complex[T]` | none | `d_in` complex amplitudes | Finite, with squared length 1 within 2^-12. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. One number with no unit. It is a lower limit; it can be below the true value.

- **Errors:** A size is out of range; `j` has the wrong length, a number that is not finite or is not Hermitian; `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}}
ket := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}}
result, err := diamond.LowerProduct(2, 2, j, ket)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0
```

- **Method:** Forms the output matrix for the input `ket` and takes its trace norm.


### `HermitianEigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"

- **Call:** `HermitianEigenvalues[T Float](d int, a []Complex[T], values []T) error`. Single precision: use `float32` data or the type argument, for example `HermitianEigenvalues[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. Its unit is your unit. |
| `values` | `[]T` | none | room for the result | At least `d` numbers. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The eigenvalues in `values`, in rising order, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` is too short; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 2, Im: 0}, {Re: 0, Im: 1}, {Re: 0, Im: -1}, {Re: 2, Im: 0}}
values := make([]float64, 2)
err := diamond.HermitianEigenvalues(2, a, values)
if err != nil {
	panic(err)
}
for i, x := range values {
	if x != 0 {
		fmt.Printf("values[%d] %.6g\n", i, x)
	}
}
```

```text
values[0] 1
values[1] 3
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `HermitianEigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.

- **Call:** `HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `HermitianEigen[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |
| `values` | `[]T` | none | room for at least `d` numbers. | None beyond the type. |
| `vectors` | `[]diamond.Complex[T]` | none | room for at least `d * d` complex numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `values` or `vectors` is too short; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 2, Im: 0}, {Re: 0, Im: 1}, {Re: 0, Im: -1}, {Re: 2, Im: 0}}
values := make([]float64, 2)
vectors := make([]diamond.Complex[float64], 4)
err := diamond.HermitianEigen(2, a, values, vectors)
if err != nil {
	panic(err)
}
for i, x := range values {
	if x != 0 {
		fmt.Printf("values[%d] %.6g\n", i, x)
	}
}
for i, z := range vectors {
	if z.Re != 0 || z.Im != 0 {
		fmt.Printf("vectors[%d] %.6g %.6g\n", i, z.Re, z.Im)
	}
}
```

```text
values[0] 1
values[1] 3
vectors[0] 0.707107 0
vectors[1] 0.707107 0
vectors[2] 0 0.707107
vectors[3] 0 -0.707107
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `PsdSqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.

- **Call:** `PsdSqrt[T Float](d int, a, out []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `PsdSqrt[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row. | Hermitian, with no eigenvalue below a small negative limit. Its unit is your unit. |
| `out` | `[]diamond.Complex[T]` | none | room for at least `d * d` complex numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; `out` is too short; an eigenvalue is clearly negative; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 4, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
out := make([]diamond.Complex[float64], 4)
err := diamond.PsdSqrt(2, a, out)
if err != nil {
	panic(err)
}
for i, z := range out {
	if z.Re != 0 || z.Im != 0 {
		fmt.Printf("out[%d] %.6g %.6g\n", i, z.Re, z.Im)
	}
}
```

```text
out[0] 2 0
out[3] 1 0
```

- **Method:** Takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `TraceNorm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.

- **Call:** `TraceNorm[T Float](d int, a []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `TraceNorm[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. One number, 0 or more, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 2, Im: 0}, {Re: 0, Im: 1}, {Re: 0, Im: -1}, {Re: 2, Im: 0}}
result, err := diamond.TraceNorm(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
4
```

- **Method:** Sums the absolute values of the eigenvalues.

### `OperatorNorm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.

- **Call:** `OperatorNorm[T Float](d int, a []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `OperatorNorm[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row. | All numbers are finite. The matrix must be Hermitian. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. One number, 0 or more, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; `a` has the wrong length, has a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 2, Im: 0}, {Re: 0, Im: 1}, {Re: 0, Im: -1}, {Re: 2, Im: 0}}
result, err := diamond.OperatorNorm(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
3
```

- **Method:** Takes the largest absolute value of the eigenvalues.

### `SchattenNorm`

- **In plain words:** Gives one size number of a matrix. The number `p` picks how the singular values count: `p = 1` is the trace norm, and a large `p` gives nearly the operator norm. Use it when you need a norm between those two.

- **Call:** `SchattenNorm[T Float](d int, a []Complex[T], p T) (T, error)`. Single precision: use `float32` data or the type argument, for example `SchattenNorm[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the matrix size | A count from 1 to 16. |
| `a` | `[]diamond.Complex[T]` | your unit | the matrix, `d * d` complex numbers, row by row, all finite. | The matrix must be Hermitian. Its unit is your unit. |
| `p` | `T` | none | the norm order | A finite number of at least 1. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The norm, a number of at least 0, in the unit of `a`.

- **Errors:** `d` is outside 1 to 16; or `a` has the wrong length, a number that is not finite or is not Hermitian; or `p` is not finite or is less than 1; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
a := []diamond.Complex[float64]{{Re: 2, Im: 0}, {Re: 0, Im: 1}, {Re: 0, Im: -1}, {Re: 2, Im: 0}}
result, err := diamond.SchattenNorm(2, a, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
3.16228
```

- **Method:** The `p`-th root of the sum of the `p`-th powers of the absolute eigenvalues.

### `StateFidelity`

- **In plain words:** Tells you how close two quantum states are. A result of 1 means equal states. A result of 0 means states that a test can always tell apart.

- **Call:** `StateFidelity[T Float](d int, rho, sigma []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `StateFidelity[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the state size | A count from 1 to 16. |
| `rho` | `[]diamond.Complex[T]` | none | the first state | `d * d` complex numbers, Hermitian, row by row. |
| `sigma` | `[]diamond.Complex[T]` | none | the second state | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The fidelity, a number from 0 to 1, with no unit. You must give states with trace 1 and no negative eigenvalue.

- **Errors:** `d` is outside 1 to 16; or `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
rho := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}}
sigma := []diamond.Complex[float64]{{Re: 0.5, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0.5, Im: 0}}
result, err := diamond.StateFidelity(2, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.5
```

- **Method:** The square of the trace norm of the product of the square roots of the two states.


### `PauliDiagonalDiamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.

- **Call:** `PauliDiagonalDiamond[T Float](n int, c []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `PauliDiagonalDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | the number of qubits | A count from 1 to 4. |
| `c` | `[]T` | none | `4^n` finite weights, with no unit, in the order I, X, Y, Z for each qubit (the first qubit is the most significant). | The weights can be negative. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The sum of the absolute values of the weights, with no unit.

- **Errors:** `n` is outside 1 to 4; or `c` has a length other than `4^n` or a number that is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
c := []float64{1.0, 0.9, 0.9, 0.8}
result, err := diamond.PauliDiagonalDiamond(1, c)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
3.6
```

- **Method:** Sums the absolute values of the weights.

### `PauliChannelDiamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.

- **Call:** `PauliChannelDiamond[T Float](n int, p, q []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `PauliChannelDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | the number of qubits | A count from 1 to 4. |
| `p` | `[]T` | none | `4^n` probabilities of the first channel | Each from 0 to 1, in the order I, X, Y, Z for each qubit. |
| `q` | `[]T` | none | the probabilities of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.

- **Errors:** `n` is outside 1 to 4; or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
p := []float64{0.7, 0.1, 0.1, 0.1}
q := []float64{0.25, 0.25, 0.25, 0.25}
result, err := diamond.PauliChannelDiamond(1, p, q)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.9
```

- **Method:** Sums the absolute differences of the probabilities.

### `QubitPtmDiamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.

- **Call:** `QubitPtmDiamond[T Float](a, b []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `QubitPtmDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | none | three finite numbers for the X, Y and Z entries of the first channel, with no unit. | The identity entry is always 1. |
| `b` | `[]T` | none | three numbers for the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, with no unit. The function does not check that the channels are physical.

- **Errors:** `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
a := []float64{0.9, 0.9, 0.8}
b := []float64{1.0, 1.0, 1.0}
result, err := diamond.QubitPtmDiamond(a, b)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.2
```

- **Method:** Turns each channel into four Pauli probabilities and sums their absolute differences.

### `DepolarizingDiamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.

- **Call:** `DepolarizingDiamond[T Float](d int, p, q T) (T, error)`. Single precision: use `float32` data or the type argument, for example `DepolarizingDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size, a count from 1 to 16. | It is the dimension, and not the number of qubits. |
| `p` | `T` | none | the weight of the first channel | A finite number with no unit. |
| `q` | `T` | none | the weight of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, with no unit. It is 0 when `d` is 1.

- **Errors:** `d` is outside 1 to 16; or `p` or `q` is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
result, err := diamond.DepolarizingDiamond(2, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.3
```

- **Method:** The formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `WeylChannelDiamond`

- **In plain words:** Tells you how far apart two Weyl channels are. A Weyl channel applies one of `d * d` shift-and-phase operations at random. Use it for noisy systems of 1 to 4 levels.

- **Call:** `WeylChannelDiamond[T Float](d int, p, q []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `WeylChannelDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size | A count from 1 to 4. |
| `p` | `[]T` | none | the probabilities of the first channel | `d * d` finite numbers from 0 to 1. |
| `q` | `[]T` | none | the probabilities of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, a number with no unit, from 0 to 2.

- **Errors:** `d` is outside 1 to 4; or `p` or `q` has the wrong length or a number that is not finite or is outside 0 to 1. The sums of `p` and `q` are not checked. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
p := []float64{0.7, 0.1, 0.1, 0.1}
q := []float64{0.25, 0.25, 0.25, 0.25}
result, err := diamond.WeylChannelDiamond(2, p, q)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.9
```

- **Method:** The sum of the absolute differences of the probabilities.

### `DephasingDiamond`

- **In plain words:** Tells you how far apart two dephasing channels are. A dephasing channel keeps the 0 and 1 levels and blurs the phase between them. Use it when the only noise is phase noise.

- **Call:** `DephasingDiamond[T Float](d int, p, q T) (T, error)`. Single precision: use `float32` data or the type argument, for example `DephasingDiamond[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size | A count from 1 to 16. |
| `p` | `T` | none | the weight of the first channel | A finite number with no unit. |
| `q` | `T` | none | the weight of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, a number with no unit.

- **Errors:** `d` is outside 1 to 16; or `p` or `q` is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
result, err := diamond.DephasingDiamond(2, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.2
```

- **Method:** The closed formula `2 * |p - q| * (d - 1) / d`.

### `WeylChannelChoi`

- **In plain words:** Builds the Choi matrix of a Weyl channel from its probabilities. Use it to pass a noisy channel to the other functions of this library.

- **Call:** `WeylChannelChoi[T Float](d int, p []T, out []Complex[T]) error`. Single precision: use `float32` data or the type argument, for example `WeylChannelChoi[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size | A count from 1 to 4. |
| `p` | `[]T` | none | the probabilities of the channel | `d * d` finite numbers from 0 to 1. |
| `out` | `[]diamond.Complex[T]` | none | room for the result | At least `d^4` complex numbers. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The Choi matrix with no scaling, row by row, in `out`. The entries have no unit.

- **Errors:** `d` is outside 1 to 4; or `p` has the wrong length or a number that is not finite or is outside 0 to 1; or `out` is too short. The sum of `p` is not checked. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
p := []float64{0.7, 0.1, 0.1, 0.1}
out := make([]diamond.Complex[float64], 16)
err := diamond.WeylChannelChoi(2, p, out)
if err != nil {
	panic(err)
}
for i, z := range out {
	if z.Re != 0 {
		fmt.Printf("out[%d] %.6g\n", i, z.Re)
	}
}
```

```text
out[0] 0.8
out[3] 0.6
out[5] 0.2
out[10] 0.2
out[12] 0.6
out[15] 0.8
```

- **Method:** The sum of the probabilities times the Choi matrices of the shift-and-phase operations.


### `PauliTwirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.

- **Call:** `PauliTwirl[T Float](n int, j []Complex[T], out []T) error`. Single precision: use `float32` data or the type argument, for example `PauliTwirl[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | the number of qubits | 1 or 2. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |
| `out` | `[]T` | none | room for at least `4^n` numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.

- **Errors:** `n` is not 1 or 2; `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
out := make([]float64, 4)
err := diamond.PauliTwirl(1, j, out)
if err != nil {
	panic(err)
}
for i, x := range out {
	if x != 0 {
		fmt.Printf("out[%d] %.6g\n", i, x)
	}
}
```

```text
out[0] 1
```

- **Method:** Projects the Choi matrix on each Pauli operation.

### `AverageGateFidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.

- **Call:** `AverageGateFidelity[T Float](d int, j []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `AverageGateFidelity[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size, a count from 1 to 4. | It is the dimension, and not the number of qubits. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. A number with no unit, up to 1. The function does not check that the channel is valid.

- **Errors:** `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
result, err := diamond.AverageGateFidelity(2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1
```

- **Method:** Finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

### `PauliTransferMatrix`

- **In plain words:** Writes a channel as a table of real numbers that shows how it changes each Pauli operation. Use it to read the noise of a gate by eye.

- **Call:** `PauliTransferMatrix[T Float](n int, j []Complex[T], out []T) error`. Single precision: use `float32` data or the type argument, for example `PauliTransferMatrix[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | the number of qubits | 1 or 2. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |
| `out` | `[]T` | none | room for at least `16^n` real numbers. | None beyond the type. |

- **Result:** The function returns only `error`. It writes the result into the output slices. The transfer matrix, row by row, in `out`. The entries have no unit. The order of rows and columns is I, X, Y, Z for each qubit.

- **Errors:** `n` is outside 1 to 2; or `j` has the wrong length, a number that is not finite or is not Hermitian; or `out` is too short. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
out := make([]float64, 16)
err := diamond.PauliTransferMatrix(1, j, out)
if err != nil {
	panic(err)
}
for i, x := range out {
	if x != 0 {
		fmt.Printf("out[%d] %.6g\n", i, x)
	}
}
```

```text
out[0] 1
out[5] 1
out[10] 1
out[15] 1
```

- **Method:** Each entry is the real part of the trace of one Pauli operation times the channel applied to another, divided by `d`.

### `ProcessFidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, for an input that is entangled with a copy of itself. A result of 1 means a perfect "do nothing".

- **Call:** `ProcessFidelity[T Float](d int, j []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `ProcessFidelity[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the system size | A count from 1 to 4. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. A number with no unit, up to 1. The function does not check that the channel is valid.

- **Errors:** `d` is outside 1 to 4; or `j` has the wrong length, a number that is not finite or is not Hermitian. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
result, err := diamond.ProcessFidelity(2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1
```

- **Method:** The overlap of the Choi matrix with the Choi matrix of doing nothing, divided by `d^2`.

### `Unitarity`

- **In plain words:** Tells you how much of a channel is a perfect, reversible change. A result of 1 means a unitary channel. A smaller result means more noise.

- **Call:** `Unitarity[T Float](n int, j []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `Unitarity[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | count | the number of qubits | 1 or 2. |
| `j` | `[]diamond.Complex[T]` | none | the Choi matrix with no scaling | Hermitian, with `d^4` finite complex numbers, where `d = 2^n`. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. A number with no unit, up to 1. The function assumes that the channel keeps the trace and does not check it.

- **Errors:** `n` is outside 1 to 2; or `j` has the wrong length, a number that is not finite or is not Hermitian. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
j := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
result, err := diamond.Unitarity(1, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1
```

- **Method:** The sum of the squares of the transfer matrix entries that are not in the first row or column, divided by `d^2 - 1`.


### `UnitaryDiamondFromPhases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.

- **Call:** `UnitaryDiamondFromPhases[T Float](phases []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiamondFromPhases[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | `[]T` | radian | 1 to 16 finite angles in radians, the eigenphases of the first gate's conjugate times the second gate. | Their order and a common shift do not matter. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, a number from 0 to 2, with no unit.

- **Errors:** `phases` is empty, has more than 16 values, or has a value that is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
phases := []float64{0.0, 1.0}
result, err := diamond.UnitaryDiamondFromPhases(phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.958851
```

- **Method:** Finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `UnitaryDiamondQubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.

- **Call:** `UnitaryDiamondQubit[T Float](u, v []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiamondQubit[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[]diamond.Complex[T]` | none | the first gate | 4 complex numbers (a 2 by 2 matrix, row by row), finite and unitary within 2^-12 per entry. |
| `v` | `[]diamond.Complex[T]` | none | the second gate | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.

- **Errors:** `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
u := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
v := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: -1, Im: 0}}
result, err := diamond.UnitaryDiamondQubit(u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
2
```

- **Method:** Forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `UnitaryDiamondCopiesFromPhases`

- **In plain words:** Tells you how far apart two unitary gates are when you may use the gate `copies` times in a row. More copies make the gates easier to tell apart.

- **Call:** `UnitaryDiamondCopiesFromPhases[T Float](phases []T, copies uint32) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiamondCopiesFromPhases[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | `[]T` | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |
| `copies` | `uint32` | count | the number of uses | A whole number of at least 1. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The diamond distance, a number from 0 to 2, with no unit.

- **Errors:** `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or `copies` is 0. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
phases := []float64{0.0, 1.0}
result, err := diamond.UnitaryDiamondCopiesFromPhases(phases, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1.68294
```

- **Method:** The same arc formula as for one use, with the angle multiplied by `copies`.

### `CopiesForPerfectDiscrimination`

- **In plain words:** Tells you how many uses of two unitary gates you need to tell them apart with no error. Use it to plan an experiment.

- **Call:** `CopiesForPerfectDiscrimination[T Float](phases []T) (uint32, error)`. Single precision: use `float32` data or the type argument, for example `CopiesForPerfectDiscrimination[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | `[]T` | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |

- **Result:** Type `(uint32, error)`. The smallest count of uses, a whole number of at least 1.

- **Errors:** `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or the gates are equal, or the count does not fit in 32 bits (the calculation has no value). Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
phases := []float64{0.0, 1.0}
result, err := diamond.CopiesForPerfectDiscrimination(phases)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", result)
```

```text
4
```

- **Method:** The smallest count `N` with `N * a >= pi`, where `a` is the width of the arc that holds the phases, in radians.


### `HelstromSuccess`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.

- **Call:** `HelstromSuccess[T Float](d int, prior T, rho, sigma []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `HelstromSuccess[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | the state size | A count from 1 to 16. |
| `prior` | `T` | none | the first guess for the first state | From 0 to 1. |
| `rho` | `[]diamond.Complex[T]` | none | the first state | `d * d` complex numbers, Hermitian, row by row. |
| `sigma` | `[]diamond.Complex[T]` | none | the second state | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.

- **Errors:** `d` is outside 1 to 16; `prior` is not finite or is outside 0 to 1; `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian; or the calculation does not finish. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct. Go gives `*diamond.NoValueError` when the calculation has no value; test it with `errors.Is(err, diamond.ErrNoValue)`. Correct the input, or the matrix may be too ill-conditioned.

- **Example:**

```go
rho := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}}
sigma := []diamond.Complex[float64]{{Re: 0.5, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 0.5, Im: 0}}
result, err := diamond.HelstromSuccess(2, 0.5, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.75
```

- **Method:** The Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `UnitaryDiscriminationFromPhases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.

- **Call:** `UnitaryDiscriminationFromPhases[T Float](prior T, phases []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiscriminationFromPhases[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first gate | A finite number from 0 to 1. |
| `phases` | `[]T` | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `phases` is empty, has more than 16 values, or has a value that is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
phases := []float64{0.0, 1.0}
result, err := diamond.UnitaryDiscriminationFromPhases(0.5, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.739713
```

- **Method:** A formula from the prior and the sine of half of the shortest arc that holds the phases.

### `UnitaryDiscriminationQubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.

- **Call:** `UnitaryDiscriminationQubit[T Float](prior T, u, v []Complex[T]) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiscriminationQubit[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first gate | A finite number from 0 to 1. |
| `u` | `[]diamond.Complex[T]` | none | the first gate | 4 complex numbers (a 2 by 2 matrix, row by row), unitary within 2^-12 per entry. |
| `v` | `[]diamond.Complex[T]` | none | the second gate | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
u := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: 1, Im: 0}}
v := []diamond.Complex[float64]{{Re: 1, Im: 0}, {Re: 0, Im: 0}, {Re: 0, Im: 0}, {Re: -1, Im: 0}}
result, err := diamond.UnitaryDiscriminationQubit(0.5, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1
```

- **Method:** The same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `UnitaryDiscriminationCopiesFromPhases`

- **In plain words:** Tells you the best chance to name the right unitary gate when you hold one of two known gates and may use the gate `copies` times in a row. Use it with your first guess as the prior.

- **Call:** `UnitaryDiscriminationCopiesFromPhases[T Float](prior T, phases []T, copies uint32) (T, error)`. Single precision: use `float32` data or the type argument, for example `UnitaryDiscriminationCopiesFromPhases[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first gate | A finite number from 0 to 1. |
| `phases` | `[]T` | radian | 1 to 16 finite angles in radians | The eigenphases of the first gate's conjugate times the second gate. |
| `copies` | `uint32` | count | the number of uses | A whole number of at least 1. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `phases` has fewer than 1 or more than 16 numbers, or a number that is not finite; or `copies` is 0. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
phases := []float64{0.0, 1.0}
result, err := diamond.UnitaryDiscriminationCopiesFromPhases(0.5, phases, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.920735
```

- **Method:** The Helstrom formula with the diamond distance of the two gates for that number of uses.

### `PauliChannelDiscrimination`

- **In plain words:** Tells you the best chance to name the right Pauli channel when you hold one of two known ones. Use it with your first guess as the prior.

- **Call:** `PauliChannelDiscrimination[T Float](prior T, n int, p, q []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `PauliChannelDiscrimination[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first channel | A finite number from 0 to 1. |
| `n` | `int` | count | the number of qubits | A count from 1 to 4. |
| `p` | `[]T` | none | the probabilities of the first channel | `4^n` numbers from 0 to 1. |
| `q` | `[]T` | none | the probabilities of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `n` is outside 1 to 4; or `p` or `q` has the wrong length or a number that is not finite or is outside 0 to 1. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
p := []float64{0.7, 0.1, 0.1, 0.1}
q := []float64{0.25, 0.25, 0.25, 0.25}
result, err := diamond.PauliChannelDiscrimination(0.5, 1, p, q)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.725
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

### `DepolarizingDiscrimination`

- **In plain words:** Tells you the best chance to name the right depolarizing channel when you hold one of two known ones. Use it with your first guess as the prior.

- **Call:** `DepolarizingDiscrimination[T Float](prior T, d int, p, q T) (T, error)`. Single precision: use `float32` data or the type argument, for example `DepolarizingDiscrimination[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first channel | A finite number from 0 to 1. |
| `d` | `int` | count | the system size | A count from 1 to 16. |
| `p` | `T` | none | the weight of the first channel | A finite number with no unit. |
| `q` | `T` | none | the weight of the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `d` is outside 1 to 16; or `p` or `q` is not finite. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
result, err := diamond.DepolarizingDiscrimination(0.5, 2, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.575
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

### `QubitPtmDiscrimination`

- **In plain words:** Tells you the best chance to name the right qubit channel when you hold one of two known ones. Each channel is given by three numbers. Use it with your first guess as the prior.

- **Call:** `QubitPtmDiscrimination[T Float](prior T, a, b []T) (T, error)`. Single precision: use `float32` data or the type argument, for example `QubitPtmDiscrimination[float32]`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | the first guess for the first channel | A finite number from 0 to 1. |
| `a` | `[]T` | none | three finite numbers for the X | Y and Z entries of the first channel, with no unit. |
| `b` | `[]T` | none | three numbers for the second channel | In the same form. |

- **Result:** Type `(T, error)`, where `T` is `float32` or `float64`. The best success probability, a number from 0 to 1.

- **Errors:** `prior` is not finite or is outside 0 to 1; or `a` or `b` does not hold 3 finite numbers. Go gives `*diamond.InvalidInputError` for a bad argument; test it with `errors.Is(err, diamond.ErrInvalidInput)`. The field `Name` names the argument to correct.

- **Example:**

```go
a := []float64{0.9, 0.9, 0.8}
b := []float64{1.0, 1.0, 1.0}
result, err := diamond.QubitPtmDiscrimination(0.5, a, b)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.55
```

- **Method:** The Helstrom formula with the diamond distance of the two channels.

## Errors

A function that can fail returns `error`. A nil error means success.

- `*diamond.InvalidInputError` reports a bad argument. Its fields are `Name` (the argument, in the spelling of the Rust library, such as `d_in`) and `Reason`. Its text is `invalid input {Name}: {Reason}`.
- `*diamond.NoValueError` reports a calculation that has no value. Its field is `Reason`. Its text is `no value: {Reason}`. This happens when an eigenvalue loop does not finish, or when no copy count gives perfect discrimination.
- Test the kind with `errors.Is(err, diamond.ErrInvalidInput)` or `errors.Is(err, diamond.ErrNoValue)`. Test and read the fields with `errors.As`, as in the second quick start program.
- The functions check the arguments in order. The first fault wins.

## Number types

- `diamond.Float` is the set `~float32 | ~float64`. The type `T` of a function comes from the data you pass, or from a type argument, for example `TraceNorm[float32]`.
- `diamond.Complex[T]` holds a complex number in the fields `Re` and `Im`. `NewComplex`, `ComplexReal`, `ComplexZero` and `ComplexOne` make one.
- `diamond.Bounds[T]` holds the fields `Lower` and `Upper`.
- `diamond.MaxDim` is 16, the largest matrix side. `diamond.Version` is the library version, "0.1.1".
- A count of copies is a `uint32`. All other counts are `int`.

## Accuracy

The Go code takes the same steps as the Rust code. Each result was compared with a reference value that was made with 60-digit arithmetic, and with the Rust result. The Go tests keep every result within the limit of its function: a small multiple (up to 128) of the rounding step of the type times the size of the result. The Rust code had the largest error on `diamond_bounds`: 9.549 of those units in double precision and 7.634 in single precision.

Go uses other math routines than Rust. A Go result can differ from the Rust result in the last bits. Results are not bit-identical.

## Release notes

- Unreleased: the Go package in the `go/` folder. Build it from a checkout. `go get` does not work yet.
- Go versions will be the git tag `go/vX.Y.Z`, with the version of the Rust crate. Version 0 makes no promise of stability.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues). Reference: [pkg.go.dev](https://pkg.go.dev/ricemath.com/diamond) (shown after the first release).

## Technical notes

- The Go functions are a port of the Rust functions. Products that feed a sum are written `T(x*y) + z`. The conversion rounds the product, so no machine can fuse it into one multiply-add.
- Go computes the `float32` transcendental functions in `float64` and rounds to `float32`.
- The Go tests replay the reference tables of the repository, and check the functions with mathematical properties and expected errors. The page examples are run by `go/readme_examples_test.go`.
- The folder `go/cgo` holds a second package that calls the C library. The pure Go package does not use it.
- The full maintainer notes are in [docs/go.md](https://github.com/ricemath/ricemath-diamond/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
