# diamond, for Go

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-diamond/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-diamond/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-diamond/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-diamond/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-diamond/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-diamond/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-diamond/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-diamond/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-diamond/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-diamond/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-diamond/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-diamond/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-diamond/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-diamond/blob/main/docs/pages/under-construction.md#vb)
>>>>>>> 737b90cabf639381d794df8c54bc399666b52b49

Package `diamond` calculates diamond-norm distances between quantum channels, and bounds on the diamond norm from a Choi matrix.

Some machines change a small quantum system in a known way. Examples are a quantum computer gate and a noisy wire. Two such machines can look alike and still act a little differently. This library gives a number for how different they are. A small number means that nothing can tell them apart easily. A large number means that a test can tell them apart almost every time.

The package is pure Go. It needs no cgo, no solver and no other module. It works with systems of 16 levels or fewer.

## Install

Go 1.24 or later is needed. Install the module with `go get ricemath.com/diamond@v0.1.2`, or build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-diamond
cd ricemath-diamond/go
go test ./...
```

To use the package in your own program, make a Go workspace that holds your module and the checkout:

```sh
mkdir myprog && cd myprog
go mod init example.com/myprog
go work init . ../ricemath-diamond/go
```

Supported platforms are all those that Go 1.24 supports. The import line is `import diamond "ricemath.com/diamond"`.

## Quick start

This program turns a channel, given as Kraus operators, into its Choi matrix.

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

This program gives an error. The matrix is not Hermitian, and the program tests the error.

```go
package main

import (
	"errors"
	"fmt"

	diamond "ricemath.com/diamond"
)

func main() {
	a := []diamond.Complex[float64]{{Re: 1}, {Re: 2}, {Re: 0}, {Re: 1}}
	values := make([]float64, 2)
	err := diamond.HermitianEigenvalues(2, a, values)
	var bad *diamond.InvalidInputError
	fmt.Println(errors.Is(err, diamond.ErrInvalidInput), errors.As(err, &bad))
	fmt.Println(bad.Name)
}
```

```text
true true
a
```

## Functions

The next table is the index. Each name links to its section. The names in the second table have no section yet; they work in the same way.

| Go name | What it does |
|---|---|
| [`HermitianEigenvalues`](#hermitianeigenvalues) | Eigenvalues of a Hermitian matrix. |
| [`HermitianEigen`](#hermitianeigen) | Eigenvalues and directions of a Hermitian matrix. |
| [`PsdSqrt`](#psdsqrt) | Square root of a matrix with no negative eigenvalue. |
| [`TraceNorm`](#tracenorm) | Sum of the absolute eigenvalues. |
| [`OperatorNorm`](#operatornorm) | Largest absolute eigenvalue. |
| [`HelstromSuccess`](#helstromsuccess) | Best chance to name one of two states. |
| [`ChoiFromKraus`](#choifromkraus) | Choi matrix from Kraus operators. |
| [`ChoiOfUnitary`](#choiofunitary) | Choi matrix of one gate. |
| [`ChoiOutputTrace`](#choioutputtrace) | Sum out the output part of a Choi matrix. |
| [`NewDiamondBounds`](#newdiamondbounds) | Lower and upper limit of a diamond norm. |
| [`DistanceBounds`](#distancebounds) | Limits of the distance of two channels. |
| [`LowerAt`](#lowerat) | Lower limit for one input state. |
| [`LowerProduct`](#lowerproduct) | Lower limit for one pure input state. |
| [`UnitaryDiamondFromPhases`](#unitarydiamondfromphases) | Distance of two gates from phases. |
| [`UnitaryDiamondQubit`](#unitarydiamondqubit) | Distance of two one-qubit gates. |
| [`PauliDiagonalDiamond`](#paulidiagonaldiamond) | Diamond norm of weighted Pauli operations. |
| [`PauliChannelDiamond`](#paulichanneldiamond) | Distance of two Pauli channels. |
| [`QubitPtmDiamond`](#qubitptmdiamond) | Distance of two one-qubit Pauli channels. |
| [`DepolarizingDiamond`](#depolarizingdiamond) | Distance of two depolarizing channels. |
| [`UnitaryDiscriminationFromPhases`](#unitarydiscriminationfromphases) | Best guess chance for two gates, from phases. |
| [`UnitaryDiscriminationQubit`](#unitarydiscriminationqubit) | Best guess chance for two one-qubit gates. |
| [`PauliTwirl`](#paulitwirl) | Pauli channel with the same average error. |
| [`AverageGateFidelity`](#averagegatefidelity) | How close a channel is to doing nothing. |

These functions are also in the package. They take the same kinds of inputs and give the same kinds of errors. See the doc comments on pkg.go.dev for their calls.

| Go name | What it does |
|---|---|
| `SchattenNorm`, `StateFidelity` | A norm of a matrix, and the fidelity of two states. |
| `WeylChannelDiamond`, `DephasingDiamond`, `WeylChannelChoi` | Weyl and dephasing channels. |
| `PauliTransferMatrix`, `ProcessFidelity`, `Unitarity` | Transfer matrix and fidelities. |
| `UnitaryDiamondCopiesFromPhases`, `UnitaryDiscriminationCopiesFromPhases`, `CopiesForPerfectDiscrimination` | Gates used many times. |
| `PauliChannelDiscrimination`, `DepolarizingDiscrimination`, `QubitPtmDiscrimination` | Best guess chance for two channels. |

In every example below, the lines for the package, the imports and `main` are left out. The text of each example is run by the tests of the package. In the examples, `type c = diamond.Complex[float64]` gives a short name for a complex number.

### `HermitianEigenvalues`

- **In plain words:** Finds the special numbers (eigenvalues) of a matrix, from the smallest to the largest. Use it when you need only these numbers. It answers: "What are the sizes that this matrix shows along its main directions?"
- **Call:** `func HermitianEigenvalues[T Float](d int, a []Complex[T], values []T) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | matrix size | 1 to 16 |
| `a` | `[]Complex[T]` | your unit | the matrix, row by row | length `d*d`, finite, Hermitian |
| `values` | `[]T` | unit of `a` | room for the result | length at least `d` |

- **Result:** the eigenvalues in `values`, in rising order, in the unit of `a`.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, `a` has the wrong length, has a number that is not finite or is not Hermitian, or `values` is too short. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
a := []c{{Re: 2}, {Re: 1}, {Re: 1}, {Re: 2}}
values := make([]float64, 2)
if err := diamond.HermitianEigenvalues(2, a, values); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", values)
```

```text
[1.000000 3.000000]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix.

### `HermitianEigen`

- **In plain words:** Finds the eigenvalues of a matrix and also the direction that goes with each one. Use it when you need the directions, such as to build a new matrix. The directions of equal eigenvalues are not unique.
- **Call:** `func HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors []Complex[T]) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | matrix size | 1 to 16 |
| `a` | `[]Complex[T]` | your unit | the matrix, row by row | length `d*d`, finite, Hermitian |
| `values` | `[]T` | unit of `a` | room for the eigenvalues | length at least `d` |
| `vectors` | `[]Complex[T]` | none | room for the directions | length at least `d*d` |

- **Result:** the eigenvalues in `values`, in rising order. Column `k` of `vectors` is the direction for `values[k]`. The directions have length 1 and are at right angles.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, `a` has the wrong length, has a number that is not finite or is not Hermitian, or `values` or `vectors` is too short. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
a := []c{{Re: 2}, {Re: 1}, {Re: 1}, {Re: 2}}
values := make([]float64, 2)
vectors := make([]c, 4)
if err := diamond.HermitianEigen(2, a, values, vectors); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n%.6f\n", values, vectors)
```

```text
[1.000000 3.000000]
[{0.707107 0.000000} {0.707107 0.000000} {-0.707107 0.000000} {0.707107 0.000000}]
```

- **Method:** Jacobi rotations on the lower triangle of the matrix, with the rotations collected for the vectors.

### `PsdSqrt`

- **In plain words:** Finds the square root of a matrix that has no negative eigenvalue. The answer is a matrix that gives the input when you multiply it by itself. Use it when a formula asks for the root of a state or of an operator.
- **Call:** `func PsdSqrt[T Float](d int, a, out []Complex[T]) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | matrix size | 1 to 16 |
| `a` | `[]Complex[T]` | your unit | the matrix, row by row | length `d*d`, finite, Hermitian, no eigenvalue below a small negative limit |
| `out` | `[]Complex[T]` | square root of the unit of `a` | room for the result | length at least `d*d` |

- **Result:** the root matrix in `out`. Its unit is the square root of the unit of `a`. Very small eigenvalues count as zero.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, `a` has the wrong length, has a number that is not finite or is not Hermitian, `out` is too short, or an eigenvalue is clearly negative. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
a := []c{{Re: 4}, {}, {}, {Re: 9}}
out := make([]c, 4)
if err := diamond.PsdSqrt(2, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[{2.000000 0.000000} {0.000000 0.000000} {0.000000 0.000000} {3.000000 0.000000}]
```

- **Method:** takes the eigenvalues and directions, then roots each eigenvalue and rebuilds the matrix.

### `TraceNorm`

- **In plain words:** Gives the total size of a matrix: it adds the absolute values of all eigenvalues. Use it to measure how far apart two states are. A negative eigenvalue adds as if it were positive.
- **Call:** `func TraceNorm[T Float](d int, a []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | matrix size | 1 to 16 |
| `a` | `[]Complex[T]` | your unit | the matrix, row by row | length `d*d`, finite, Hermitian |

- **Result:** one number of type `T`, 0 or more, in the unit of `a`.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, or `a` has the wrong length, has a number that is not finite or is not Hermitian. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
a := []c{{Re: 1}, {}, {}, {Re: -1}}
norm, err := diamond.TraceNorm(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", norm)
```

```text
2.000000
```

- **Method:** sums the absolute values of the eigenvalues.

### `OperatorNorm`

- **In plain words:** Gives the largest size that a matrix can stretch anything by. It is the biggest absolute eigenvalue. Use it when you need the worst case, and not the total.
- **Call:** `func OperatorNorm[T Float](d int, a []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | matrix size | 1 to 16 |
| `a` | `[]Complex[T]` | your unit | the matrix, row by row | length `d*d`, finite, Hermitian |

- **Result:** one number of type `T`, 0 or more, in the unit of `a`.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, or `a` has the wrong length, has a number that is not finite or is not Hermitian. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
a := []c{{Re: 1}, {}, {}, {Re: -3}}
norm, err := diamond.OperatorNorm(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", norm)
```

```text
3.000000
```

- **Method:** takes the largest absolute value of the eigenvalues.

### `HelstromSuccess`

- **In plain words:** Tells you the best chance to name the right state when you hold one of two known states. Use it for a measurement test of two states, with your first guess as the prior. A result of 0.5 with equal guesses means that you only guess.
- **Call:** `func HelstromSuccess[T Float](d int, prior T, rho, sigma []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | state size | 1 to 16 |
| `prior` | `T` | none | first guess for the first state | 0 to 1, finite |
| `rho` | `[]Complex[T]` | none | the first state, row by row | length `d*d`, Hermitian |
| `sigma` | `[]Complex[T]` | none | the second state | same form as `rho` |

- **Result:** the best success probability, a number from 0 to 1. Only the shape of the inputs is checked. You must give states with trace 1 and no negative eigenvalue.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, `prior` is not finite or is outside 0 to 1, or `rho` or `sigma` has the wrong length, a number that is not finite or is not Hermitian. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
rho := []c{{Re: 1}, {}, {}, {}}
sigma := []c{{Re: 0.5}, {}, {}, {Re: 0.5}}
p, err := diamond.HelstromSuccess(2, 0.5, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", p)
```

```text
0.750000
```

- **Method:** the Helstrom formula, one half of 1 plus the trace norm of the weighted difference of the states, with a limit of 1.

### `ChoiFromKraus`

- **In plain words:** Turns a channel, given as a list of small matrices (Kraus operators), into its Choi matrix. Use it when you hold a noisy process in this form and need one matrix for the other functions.
- **Call:** `func ChoiFromKraus[T Float](dIn, dOut int, kraus, out []Complex[T]) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `kraus` | `[]Complex[T]` | none | one or more blocks of `dOut` rows and `dIn` columns, row by row | not empty, whole blocks, finite |
| `out` | `[]Complex[T]` | none | room for the result | length at least `(dIn*dOut)^2` |

- **Result:** the Choi matrix in `out`, with no scaling. The function does not check that the channel keeps the trace.
- **Errors:** `*InvalidInputError` when `dIn` or `dOut` is out of range, the product is more than 16, `kraus` is empty, has a length that is not a whole number of blocks or has a number that is not finite, or `out` is too short. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
kraus := []c{{Re: 0.6}, {Re: 0.8}}
out := make([]c, 4)
if err := diamond.ChoiFromKraus(1, 2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[{0.360000 0.000000} {0.480000 0.000000} {0.480000 0.000000} {0.640000 0.000000}]
```

- **Method:** adds, for each Kraus block, the product of the block entries with the conjugate entries.

### `ChoiOfUnitary`

- **In plain words:** Gives the Choi matrix of one perfect gate. Use it when you have the gate as a single unitary matrix.
- **Call:** `func ChoiOfUnitary[T Float](d int, u, out []Complex[T]) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | count | gate size | 1 to 16; `d*d` at most 16 |
| `u` | `[]Complex[T]` | none | the unitary, row by row | length `d*d`, finite, unitary within 2^-12 (about 0.000244) per entry |
| `out` | `[]Complex[T]` | none | room for the result | length at least `d^4` |

- **Result:** the Choi matrix in `out`, with no scaling. Its trace is `d`.
- **Errors:** `*InvalidInputError` when `d` is out of range or `d*d` is more than 16, `u` has the wrong length, has a number that is not finite or is not unitary, or `out` is too short. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, j); err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f %.6f\n", j[0].Re, j[5].Re, j[10].Re, j[15].Re)
```

```text
0.000000 1.000000 1.000000 0.000000
```

- **Method:** the Kraus form with one block, `u`.

### `ChoiOutputTrace`

- **In plain words:** Sums out the output part of a Choi matrix. For a channel that keeps the trace, the answer is the identity matrix. Use it to test this property of your channel.
- **Call:** `func ChoiOutputTrace[T Float](dIn, dOut int, j, out []Complex[T]) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `j` | `[]Complex[T]` | none | the Choi matrix, row by row | length `(dIn*dOut)^2`, finite |
| `out` | `[]Complex[T]` | none | room for the result | length at least `dIn*dIn` |

- **Result:** a `dIn` by `dIn` matrix in `out`. It is the identity for a Choi matrix with no scaling of a channel that keeps the trace.
- **Errors:** `*InvalidInputError` when `dIn` or `dOut` is out of range, the product is more than 16, `j` has the wrong length or a number that is not finite, or `out` is too short. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, j); err != nil {
	panic(err)
}
out := make([]c, 4)
if err := diamond.ChoiOutputTrace(2, 2, j, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[{1.000000 0.000000} {0.000000 0.000000} {0.000000 0.000000} {1.000000 0.000000}]
```

- **Method:** adds the entries of `j` that have the same output index.

### `NewDiamondBounds`

Rust name: `diamond_bounds`.

- **In plain words:** Gives a lower and an upper limit for the diamond norm of one map. Use it when no exact formula exists. The true value is between the two numbers.
- **Call:** `func NewDiamondBounds[T Float](dIn, dOut int, j []Complex[T]) (Bounds[T], error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `j` | `[]Complex[T]` | none | the Choi matrix with no scaling, row by row | length `(dIn*dOut)^2`, finite, Hermitian |

- **Result:** a `Bounds[T]` value with the fields `Lower` and `Upper`, with no unit. The two numbers can differ.
- **Errors:** `*InvalidInputError` when `dIn` or `dOut` is out of range, the product is more than 16, or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, j); err != nil {
	panic(err)
}
b, err := diamond.NewDiamondBounds(2, 2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", b.Lower, b.Upper)
```

```text
1.000000 1.000000
```

- **Method:** the lower limit is the trace norm of `j` over `dIn`; the upper limit is the largest eigenvalue of the output trace of the absolute value of `j`, and never below the lower limit.

### `DistanceBounds`

Rust name: `diamond_distance_bounds`.

- **In plain words:** Gives a lower and an upper limit for how far apart two channels are. Use it to compare a real channel with a goal channel when no exact formula exists.
- **Call:** `func DistanceBounds[T Float](dIn, dOut int, j1, j2 []Complex[T]) (Bounds[T], error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `j1` | `[]Complex[T]` | none | the first Choi matrix with no scaling | length `(dIn*dOut)^2`, Hermitian |
| `j2` | `[]Complex[T]` | none | the second Choi matrix | same form as `j1` |

- **Result:** a `Bounds[T]` value with the fields `Lower` and `Upper`, with no unit. Equal inputs give 0 and 0.
- **Errors:** `*InvalidInputError` when `dIn` or `dOut` is out of range, the product is more than 16, or `j1` or `j2` has the wrong length, a number that is not finite or is not Hermitian. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
id := []c{{Re: 1}, {}, {}, {Re: 1}}
jx, ji := make([]c, 16), make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, jx); err != nil {
	panic(err)
}
if err := diamond.ChoiOfUnitary(2, id, ji); err != nil {
	panic(err)
}
b, err := diamond.DistanceBounds(2, 2, jx, ji)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", b.Lower, b.Upper)
```

```text
2.000000 2.000000
```

- **Method:** the bounds of `NewDiamondBounds` for the difference `j1 - j2`.

### `LowerAt`

Rust name: `diamond_lower_at`.

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen input state. Use it when you know a good input state and want a quick, sure lower number.
- **Call:** `func LowerAt[T Float](dIn, dOut int, j, sigma []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `j` | `[]Complex[T]` | none | the Choi matrix of the difference | length `(dIn*dOut)^2`, Hermitian |
| `sigma` | `[]Complex[T]` | none | the input state | length `dIn*dIn`, Hermitian, trace 1 within 2^-12, no negative eigenvalue |

- **Result:** one number of type `T` with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `*InvalidInputError` when a size is out of range, `j` or `sigma` has the wrong length, a number that is not finite or is not Hermitian, or the trace of `sigma` is not 1 within 2^-12. Correct the input that `Name` gives. `*NoValueError` when `sigma` has a clearly negative eigenvalue or the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
id := []c{{Re: 1}, {}, {}, {Re: 1}}
jx, ji := make([]c, 16), make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, jx); err != nil {
	panic(err)
}
if err := diamond.ChoiOfUnitary(2, id, ji); err != nil {
	panic(err)
}
diff := make([]c, 16)
for i := range diff {
	diff[i] = c{Re: jx[i].Re - ji[i].Re, Im: jx[i].Im - ji[i].Im}
}
sigma := []c{{Re: 0.5}, {}, {}, {Re: 0.5}}
low, err := diamond.LowerAt(2, 2, diff, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", low)
```

```text
2.000000
```

- **Method:** takes the trace norm of the output of `j` with the square root of `sigma` on both sides of the input part.

### `LowerProduct`

Rust name: `diamond_lower_product`.

- **In plain words:** Gives a lower limit for the diamond norm of a difference of channels, for one chosen pure input state. Use it when you can write your input as a single list of amplitudes.
- **Call:** `func LowerProduct[T Float](dIn, dOut int, j, ket []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dIn` | `int` | count | input size | 1 to 16 |
| `dOut` | `int` | count | output size | 1 to 16; `dIn*dOut` at most 16 |
| `j` | `[]Complex[T]` | none | the Choi matrix of the difference | length `(dIn*dOut)^2`, Hermitian |
| `ket` | `[]Complex[T]` | none | the amplitudes of the input | length `dIn`, finite, squared length 1 within 2^-12 |

- **Result:** one number of type `T` with no unit. It is a lower limit; it can be below the true value.
- **Errors:** `*InvalidInputError` when a size is out of range, `j` has the wrong length, a number that is not finite or is not Hermitian, or `ket` has the wrong length, a number that is not finite or a squared length that is not 1 within 2^-12. Correct the input that `Name` gives. `*NoValueError` when the calculation does not finish.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
id := []c{{Re: 1}, {}, {}, {Re: 1}}
jx, ji := make([]c, 16), make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, jx); err != nil {
	panic(err)
}
if err := diamond.ChoiOfUnitary(2, id, ji); err != nil {
	panic(err)
}
diff := make([]c, 16)
for i := range diff {
	diff[i] = c{Re: jx[i].Re - ji[i].Re, Im: jx[i].Im - ji[i].Im}
}
low, err := diamond.LowerProduct(2, 2, diff, []c{{Re: 1}, {}})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", low)
```

```text
2.000000
```

- **Method:** forms the output matrix for the input `ket` and takes its trace norm.

### `UnitaryDiamondFromPhases`

- **In plain words:** Tells you how far apart two perfect gates are, when you know the angles of the gate "ratio". A result of 0 means equal gates. A result of 2 means gates that a test can always tell apart.
- **Call:** `func UnitaryDiamondFromPhases[T Float](phases []T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | `[]T` | radians | the eigenphases of the first gate's conjugate times the second gate | 1 to 16 values, finite; order and a common shift do not matter |

- **Result:** the diamond distance, a number from 0 to 2, with no unit.
- **Errors:** `*InvalidInputError` when `phases` is empty, has more than 16 values, or has a value that is not finite. Correct `phases`.
- **Example:**

```go
d, err := diamond.UnitaryDiamondFromPhases([]float64{0, math.Pi / 2})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
```

```text
1.414214
```

- **Method:** finds the shortest arc that holds all phases, `a`, and gives 2 times the sine of `a / 2`, or 2 when `a` is at least a half turn.

### `UnitaryDiamondQubit`

- **In plain words:** Tells you how far apart two one-qubit gates are, from their matrices. Use it to compare a real gate with the goal gate.
- **Call:** `func UnitaryDiamondQubit[T Float](u, v []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[]Complex[T]` | none | the first gate, a 2 by 2 matrix, row by row | length 4, finite, unitary within 2^-12 per entry |
| `v` | `[]Complex[T]` | none | the second gate | same form as `u` |

- **Result:** the diamond distance, a number from 0 to 2, with no unit. A global phase does not change it.
- **Errors:** `*InvalidInputError` when `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. The function checks `u` first. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
id := []c{{Re: 1}, {}, {}, {Re: 1}}
x := []c{{}, {Re: 1}, {Re: 1}, {}}
d, err := diamond.UnitaryDiamondQubit(id, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
```

```text
2.000000
```

- **Method:** forms `W`, the conjugate transpose of `u` times `v`, and uses the gap of its two eigenvalues, with a stable formula.

### `PauliDiagonalDiamond`

- **In plain words:** Gives the exact diamond norm of a channel built from Pauli operations with weights. Use it when you hold the weights, which may be negative, such as for a difference of two channels.
- **Call:** `func PauliDiagonalDiamond[T Float](n int, c []T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | qubits | number of qubits | 1 to 4 |
| `c` | `[]T` | none | the weights, in the order I, X, Y, Z for each qubit (the first qubit is the most significant) | length `4^n`, finite; can be negative |

- **Result:** the sum of the absolute values of the weights, with no unit.
- **Errors:** `*InvalidInputError` when `n` is outside 1 to 4, or `c` has a length other than `4^n` or a number that is not finite. Correct the input that `Name` gives.
- **Example:**

```go
d, err := diamond.PauliDiagonalDiamond(1, []float64{0.5, -0.25, 0.25, 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
```

```text
1.500000
```

- **Method:** sums the absolute values of the weights.

### `PauliChannelDiamond`

- **In plain words:** Tells you how far apart two Pauli channels are. Use it when two noise models each give a chance for each Pauli error.
- **Call:** `func PauliChannelDiamond[T Float](n int, p, q []T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | qubits | number of qubits | 1 to 4 |
| `p` | `[]T` | probability | the first channel, in the order I, X, Y, Z for each qubit | length `4^n`, each 0 to 1 |
| `q` | `[]T` | probability | the second channel | same form as `p` |

- **Result:** the diamond distance, with no unit. It is the sum of `|p - q|` over all entries. The sums of `p` and `q` are not checked.
- **Errors:** `*InvalidInputError` when `n` is outside 1 to 4, or `p` or `q` has a length other than `4^n`, a number that is not finite, or a number outside 0 to 1. Correct the input that `Name` gives.
- **Example:**

```go
p := []float64{1, 0, 0, 0}
q := []float64{0.9, 0.05, 0.025, 0.025}
d, err := diamond.PauliChannelDiamond(1, p, q)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
```

```text
0.200000
```

- **Method:** sums the absolute differences of the probabilities.

### `QubitPtmDiamond`

- **In plain words:** Tells you how far apart two one-qubit Pauli channels are, when you give them as three diagonal numbers each. Use it when your data is in this "transfer matrix" form.
- **Call:** `func QubitPtmDiamond[T Float](a, b []T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | none | the X, Y and Z entries of the first channel; the identity entry is always 1 | length 3, finite |
| `b` | `[]T` | none | the second channel | same form as `a` |

- **Result:** the diamond distance, with no unit. The function does not check that the channels are physical.
- **Errors:** `*InvalidInputError` when `a` or `b` has a length other than 3 or a number that is not finite. The function checks `a` first. Correct the input that `Name` gives.
- **Example:**

```go
d, err := diamond.QubitPtmDiamond([]float64{1, 1, 1}, []float64{0.9, 0.9, 0.9})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
```

```text
0.150000
```

- **Method:** turns each channel into four Pauli probabilities and sums their absolute differences.

### `DepolarizingDiamond`

- **In plain words:** Tells you how far apart two depolarizing channels are. These channels blur a state toward the fully mixed state by a weight. Use it to compare two noise levels.
- **Call:** `func DepolarizingDiamond[T Float](d int, p, q T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | levels | the system size; it is the dimension, and not the number of qubits | 1 to 16 |
| `p` | `T` | none | the weight of the first channel | finite |
| `q` | `T` | none | the weight of the second channel | finite |

- **Result:** the diamond distance, with no unit. It is 0 when `d` is 1.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 16, or `p` or `q` is not finite. Correct the input that `Name` gives.
- **Example:**

```go
dist, err := diamond.DepolarizingDiamond(2, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", dist)
```

```text
0.300000
```

- **Method:** the formula 2 times `|p - q|` times `(d^2 - 1)` over `d^2`.

### `UnitaryDiscriminationFromPhases`

- **In plain words:** Tells you the best chance to guess which of two perfect gates you hold, when you know the angles of the gate "ratio". Use it with your first guess as the prior.
- **Call:** `func UnitaryDiscriminationFromPhases[T Float](prior T, phases []T) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | first guess for the first gate | 0 to 1, finite |
| `phases` | `[]T` | radians | the eigenphases of the first gate's conjugate times the second gate | 1 to 16 values, finite |

- **Result:** the best success probability, from 0 to 1. For equal gates, it is the larger of the prior and 1 minus the prior.
- **Errors:** `*InvalidInputError` when `prior` is not finite or is outside 0 to 1, or `phases` is empty, has more than 16 values, or has a value that is not finite. Correct the input that `Name` gives.
- **Example:**

```go
p, err := diamond.UnitaryDiscriminationFromPhases(0.5, []float64{0, math.Pi})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", p)
```

```text
1.000000
```

- **Method:** a formula from the prior and the sine of half of the shortest arc that holds the phases.

### `UnitaryDiscriminationQubit`

- **In plain words:** Tells you the best chance to guess which of two one-qubit gates you hold. Use it when you have the two gate matrices.
- **Call:** `func UnitaryDiscriminationQubit[T Float](prior T, u, v []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prior` | `T` | none | first guess for the first gate | 0 to 1, finite |
| `u` | `[]Complex[T]` | none | the first gate, a 2 by 2 matrix, row by row | length 4, finite, unitary within 2^-12 per entry |
| `v` | `[]Complex[T]` | none | the second gate | same form as `u` |

- **Result:** the best success probability, from 0 to 1.
- **Errors:** `*InvalidInputError` when `prior` is not finite or is outside 0 to 1, or `u` or `v` has a length other than 4, a number that is not finite or is not unitary within 2^-12. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
id := []c{{Re: 1}, {}, {}, {Re: 1}}
x := []c{{}, {Re: 1}, {Re: 1}, {}}
p, err := diamond.UnitaryDiscriminationQubit(0.5, id, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", p)
```

```text
1.000000
```

- **Method:** the same formula as for phases, with the half gap of the two eigenvalues of the conjugate of `u` times `v`.

### `PauliTwirl`

- **In plain words:** Turns a channel into the Pauli channel that has the same average error. Use it to get the chance of each Pauli error from a Choi matrix.
- **Call:** `func PauliTwirl[T Float](n int, j []Complex[T], out []T) error`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | qubits | number of qubits | 1 or 2 |
| `j` | `[]Complex[T]` | none | the Choi matrix with no scaling | `d^4` values with `d = 2^n`, finite, Hermitian |
| `out` | `[]T` | probability | room for the result | length at least `4^n` |

- **Result:** the probabilities in `out`, in the order I, X, Y, Z for each qubit. They have no unit. The function does not check that the channel is valid.
- **Errors:** `*InvalidInputError` when `n` is not 1 or 2, `j` has the wrong length, a number that is not finite or is not Hermitian, or `out` is too short. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, j); err != nil {
	panic(err)
}
out := make([]float64, 4)
if err := diamond.PauliTwirl(1, j, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 1.000000 0.000000 0.000000]
```

- **Method:** projects the Choi matrix on each Pauli operation.

### `AverageGateFidelity`

- **In plain words:** Tells you how close a channel is to doing nothing, on average over all input states. A result of 1 means a perfect "do nothing". Use it as one summary number of a gate.
- **Call:** `func AverageGateFidelity[T Float](d int, j []Complex[T]) (T, error)`. For single precision, pass `float32` data.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | levels | the system size; it is the dimension, and not the number of qubits | 1 to 4 |
| `j` | `[]Complex[T]` | none | the Choi matrix with no scaling | `d^4` values, finite, Hermitian |

- **Result:** a number of type `T` with no unit, up to 1. The function does not check that the channel is valid.
- **Errors:** `*InvalidInputError` when `d` is outside 1 to 4, or `j` has the wrong length, a number that is not finite or is not Hermitian. Correct the input that `Name` gives.
- **Example:**

```go
type c = diamond.Complex[float64]
id := []c{{Re: 1}, {}, {}, {Re: 1}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, id, j); err != nil {
	panic(err)
}
f, err := diamond.AverageGateFidelity(2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", f)
```

```text
1.000000
```

- **Method:** finds the process fidelity from the diagonal terms of `j`, then uses `(d * F + 1) / (d + 1)`.

## Errors

A function that can fail returns `error`. A nil error means success.

- `*InvalidInputError` reports a bad argument. It has the field `Name`, which is the argument, and the field `Reason`, which says what is wrong.
- `*NoValueError` reports a calculation with no value. It has the field `Reason`.
- Use `errors.Is(err, diamond.ErrInvalidInput)` or `errors.Is(err, diamond.ErrNoValue)` to find the kind.
- Use `errors.As(err, &bad)` with `var bad *diamond.InvalidInputError` to read the fields.

## Number types

`Float` is the type set `~float32 | ~float64`. Choose the precision from the data or with a type argument, for example `diamond.HermitianEigenvalues[float32]`. `Complex[T]` holds a complex number with the fields `Re` and `Im`. `Bounds[T]` holds the fields `Lower` and `Upper`. `MaxDim` is the largest matrix side, 16. `Version` is the library version. A matrix is a row-by-row slice of `Complex[T]`. You give the output slices. The functions do not make result storage.

## Accuracy

The Go code takes the same steps as the Rust code. Go `math` uses different algorithms from the Rust `libm`, so a Go result can differ from the Rust result in the last bits. Every reference result was compared with the Go result, and each Go result is inside the tolerance of its row. The tolerance is the same as in the Rust tests.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-diamond/blob/main/CHANGELOG.md).

- v0.1.2: the Go module `ricemath.com/diamond` is on the module proxy. Install it with `go get ricemath.com/diamond@v0.1.2`, or build it from a checkout.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-diamond/issues).

## Technical notes

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [the Go changelog](CHANGELOG.md). More notes on how the port is made are in https://github.com/ricemath/ricemath-diamond/blob/main/docs/go.md. The package documentation is on https://pkg.go.dev/ricemath.com/diamond.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-diamond/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
