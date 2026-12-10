# diamond

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/diamond.svg)](https://pkg.go.dev/ricemath.com/diamond)

Package `diamond` calculates diamond-norm distances between quantum channels, and bounds on the diamond norm from a Choi matrix. It is a port of the Rust crate `ricemath-diamond` of the same repository.

## Install

```sh
go get ricemath.com/diamond@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Go name | Purpose |
|---|---|
| `Float`, `Complex[T]`, `Bounds[T]`, `MaxDim`, `Version` | Type set, complex number, bounds with `Lower` and `Upper`, largest matrix side (16), library version. |
| `NewDiamondBounds`, `DistanceBounds`, `LowerAt`, `LowerProduct` | Bounds on the diamond norm from a Choi matrix. |
| `ChoiFromKraus`, `ChoiOfUnitary`, `ChoiOutputTrace` | Choi matrices and the output trace. |
| `HermitianEigenvalues`, `HermitianEigen`, `PsdSqrt` | Hermitian eigen decomposition and positive square root. |
| `TraceNorm`, `OperatorNorm`, `SchattenNorm`, `StateFidelity` | Matrix norms and state fidelity. |
| `HelstromSuccess` | Helstrom state discrimination. |
| `PauliDiagonalDiamond`, `PauliChannelDiamond`, `QubitPtmDiamond`, `DepolarizingDiamond`, `WeylChannelDiamond`, `DephasingDiamond`, `WeylChannelChoi` | Diamond norms of Pauli, depolarizing, Weyl and dephasing channels. |
| `PauliTwirl`, `AverageGateFidelity`, `PauliTransferMatrix`, `ProcessFidelity`, `Unitarity` | Twirl, fidelities and transfer matrix. |
| `UnitaryDiamondFromPhases`, `UnitaryDiamondQubit`, `UnitaryDiamondCopiesFromPhases` | Diamond distance of unitary channels. |
| `UnitaryDiscriminationFromPhases`, `UnitaryDiscriminationQubit`, `UnitaryDiscriminationCopiesFromPhases`, `CopiesForPerfectDiscrimination` | Discrimination of unitary channels. |
| `PauliChannelDiscrimination`, `DepolarizingDiscrimination`, `QubitPtmDiscrimination` | Discrimination of Pauli, depolarizing and qubit channels. |

## Errors

A function that can fail returns `error`. A nil error means success. `*InvalidInputError` reports a bad argument and has the fields `Name` and `Reason`. `*NoValueError` reports a calculation with no value and has the field `Reason`. Use `errors.Is` with `ErrInvalidInput` or `ErrNoValue` to find the kind. Use `errors.As` to read the fields.

## Accuracy

The Go code takes the same steps as the Rust code. Go `math` uses different algorithms from Rust `libm`. A Go result can differ from the Rust result in the last bits. The Go tests hold every fixture result within the tolerance of its row.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/diamond
- https://github.com/ricemath/ricemath-diamond/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
