# Go library

`go/` is a pure Go port of every public function of the Rust crate. The package is `diamond`; it uses the standard library only, without an SDP
solver. It is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating types, complex arithmetic and errors | Done |
| 2 | Hermitian eigen decomposition and positive square root | Done |
| 3 | Unitary channel distances | Done |
| 4 | Pauli distances and matrix norms | Done |
| 5 | Choi matrices and diamond bounds | Done |
| 6 | Twirl, transfer matrix and fidelities | Done |
| 7 | Discrimination and input witnesses | Done |
| 8 | Document, checked examples and README | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-diamond-rust/go`, and the package name is `diamond`. Until publication, use a
clone with a local `replace` line in your application's `go.mod`; replace the path below with your clone's `go/` directory:

```go
require github.com/ricemath/ricemath-diamond-rust/go v0.0.0

replace github.com/ricemath/ricemath-diamond-rust/go => ../ricemath-diamond-rust/go
```

Import `"github.com/ricemath/ricemath-diamond-rust/go"`. The library's own module has no third-party requirements and no `go.sum`.

## API

The type set `Float` is `~float32 | ~float64`; it also accepts named types with those underlying types. Choose precision through an input or an
explicit type argument, such as `diamond.HermitianEigenvalues[float32]`. The following names are qualified by `diamond` when called from another
package.

| Rust type, constant or error variant | Go name and fields |
|---|---|
| `Float` | `Float` type set |
| `Complex<T>` | `Complex[T]`, with `Re`, `Im` |
| `DiamondBounds<T>` | `Bounds[T]`, with `Lower`, `Upper` |
| `MAX_DIM` | `MaxDim`, 16 |
| Crate version | `Version` |
| `Error` | Built-in `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`, with `Name`, `Reason`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError`, with `Reason`; sentinel `ErrNoValue` |

| Rust function | Go function | Rust function | Go function |
|---|---|---|---|
| `diamond_bounds` | `NewDiamondBounds` | `weyl_channel_choi` | `WeylChannelChoi` |
| `diamond_distance_bounds` | `DistanceBounds` | `pauli_twirl` | `PauliTwirl` |
| `choi_from_kraus` | `ChoiFromKraus` | `average_gate_fidelity` | `AverageGateFidelity` |
| `choi_of_unitary` | `ChoiOfUnitary` | `pauli_transfer_matrix` | `PauliTransferMatrix` |
| `choi_output_trace` | `ChoiOutputTrace` | `process_fidelity` | `ProcessFidelity` |
| `hermitian_eigenvalues` | `HermitianEigenvalues` | `unitarity` | `Unitarity` |
| `hermitian_eigen` | `HermitianEigen` | `unitary_diamond_from_phases` | `UnitaryDiamondFromPhases` |
| `psd_sqrt` | `PsdSqrt` | `unitary_diamond_qubit` | `UnitaryDiamondQubit` |
| `trace_norm` | `TraceNorm` | `unitary_discrimination_from_phases` | `UnitaryDiscriminationFromPhases` |
| `operator_norm` | `OperatorNorm` | `unitary_discrimination_qubit` | `UnitaryDiscriminationQubit` |
| `helstrom_success` | `HelstromSuccess` | `unitary_diamond_copies_from_phases` | `UnitaryDiamondCopiesFromPhases` |
| `schatten_norm` | `SchattenNorm` | `unitary_discrimination_copies_from_phases` | `UnitaryDiscriminationCopiesFromPhases` |
| `state_fidelity` | `StateFidelity` | `copies_for_perfect_discrimination` | `CopiesForPerfectDiscrimination` |
| `pauli_diagonal_diamond` | `PauliDiagonalDiamond` | `pauli_channel_discrimination` | `PauliChannelDiscrimination` |
| `pauli_channel_diamond` | `PauliChannelDiamond` | `depolarizing_discrimination` | `DepolarizingDiscrimination` |
| `qubit_ptm_diamond` | `QubitPtmDiamond` | `qubit_ptm_discrimination` | `QubitPtmDiscrimination` |
| `depolarizing_diamond` | `DepolarizingDiamond` | `diamond_lower_at` | `LowerAt` |
| `weyl_channel_diamond` | `WeylChannelDiamond` | `diamond_lower_product` | `LowerProduct` |
| `dephasing_diamond` | `DephasingDiamond` |  |  |

| Rust `Complex` constructor, method or operator | Go name |
|---|---|
| `new`, `real`, `zero`, `one` | `NewComplex`, `ComplexReal`, `ComplexZero`, `ComplexOne` |
| `conj`, `norm_sqr`, `abs`, `scale`, `is_finite` | `Conj`, `NormSqr`, `Abs`, `Scale`, `IsFinite` |
| `+`, `-`, `*`, unary `-` | `Add`, `Sub`, `Mul`, `Neg` |

Distances are the full dimensionless diamond norm, in `[0,2]` for channels; halve them if a half-distance is needed. Probabilities and physical
fidelities are dimensionless in `[0,1]`. Phases are in radians. Matrix eigenvalues and norms have the input's units; `PsdSqrt` has their square-root
units. `NormSqr` has squared input units. Norms of general maps scale with their coefficients.

Matrices are row-major `[]Complex[T]`. A Choi matrix is unnormalized (trace `d` for a channel) and input first: index `i*dOut+a`, side length
`dIn*dOut <= MaxDim`. Kraus operators are consecutive row-major `dOut` by `dIn` blocks. Hermitian functions validate both triangles, then read the
lower triangle and real diagonal. The Go doc comments give each signature and argument checks.

Callers supply output slices: at least `d` reals for eigenvalues, `d*d` complex entries for eigenvectors or a square root, `(dIn*dOut)^2` for a Choi
matrix, `dIn^2` for its output trace, `4^n` reals for a Pauli twirl, and `16^n` for a Pauli transfer matrix. Extra output entries remain unchanged.
Use separate input and output storage. The library uses fixed stack work arrays.

Input validation does not certify physical channels. For example, Kraus operators are not checked for trace preservation, channel probability sums are
not checked, and twirl and channel fidelity functions assume a physical channel. See the function comments and [specifications](../spec/) for each
contract.

## Errors

Fallible functions return `error` (with a scalar or `Bounds[T]` where needed). A nil error means success. Use `errors.Is(err,
diamond.ErrInvalidInput)` or `errors.Is(err, diamond.ErrNoValue)` to identify a kind, including wrapped errors. Use `errors.As` with `var input
*diamond.InvalidInputError` or `var noValue *diamond.NoValueError` to read the fields. `Name` retains the Rust argument spelling, such as `d_in`, even
when the Go argument is `dIn`. Inputs are checked in argument order; the first failure wins. `NoValueError` reports a computation without a value,
including eigen iteration nonconvergence or no perfect discrimination within `uint32` copies.

Error strings preserve the Rust `Display` texts:

| Rust variant | Go `Error()` text |
|---|---|
| `InvalidInput` | `invalid input {name}: {reason}` |
| `NoValue` | `no value: {reason}` |

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental functions use different algorithms from Rust's `libm`; Go also computes
the `float32` transcendental operations in `float64` and rounds to `float32`. A Go result can differ from its Rust result in the last bits: the
results are not bit-identical. The Go tests hold every fixture result within that row's tolerance, using the same bounds as the Rust tests. These
fixture bounds are checks of those cases, not universal error guarantees.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product so an architecture cannot fuse it into an FMA (fused
multiply-add). This preserves the separate multiplication and addition steps of the Rust code.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, including their complex arithmetic and bounds rows. They also replay the
`fidelity`, `weyl`, `ptm`, `copies`, and `pdiscrim` tables in `tests/data/`, each with `.tsv` and `_f32.tsv` forms. Reference values come from the
generators in `tools/oracle/`. The row-specific bound is `k*eps*scale`, with `eps = 2^-52` or `2^-23`. Tests compare route O oracle values, route X
values where present, expected errors, and mathematical properties. The fixture manifest protects the inputs.

From the repository root, run the complete gate with `nice -n 10 tools/gate.sh`. Its Go steps run the following commands (optional tools run when
installed):

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

`golangci-lint` uses `go/.golangci.yml`; neither formatter may list a file. The gate checks that the module has no `require` and no `go.sum`. Without
a C compiler, the gate runs plain tests with `CGO_ENABLED=0` in place of race tests. Cross builds include big-endian `linux/s390x`.

Run the five examples and document checks with `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

[go/example_test.go](../go/example_test.go) contains five executable examples, each with a checked `Output` block. They use the first successful
fixture row for each function, and the first `hermitian_eigenvalues` error row (`InvalidInput:d`). Numbers print to 10 significant digits. The
following two function bodies are copied from the marked regions of that file; use the import above and also import `fmt` and `errors` from the
standard library. `TestDocsGoHoldsTheExample` checks the code and combined output below; `TestDocsGoNamesEveryFunction` checks the 37 function names
against the port map.

```go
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
```

```go
err := diamond.HermitianEigenvalues[float64](0, nil, nil)
fmt.Printf("invalid input: %t\n", errors.Is(err, diamond.ErrInvalidInput))
var input *diamond.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
J[0]: 0.03095184867 0
J[1]: 0.1608845572 -0.06410921676
J[2]: 0.1608845572 0.06410921676
J[3]: 0.969048174 0
invalid input: true
field: d; reason: must be in 1 ..= MAX_DIM
error: invalid input d: must be in 1 ..= MAX_DIM
```

## cgo package

Import `github.com/ricemath/ricemath-diamond-rust/go/cgo` as `diamondcgo` to get
Rust results through the C library. Build the static library from the repository
root before building a Go application that imports this package:

```sh
cargo build --release -p ricemath-diamond-capi
```

Enable cgo and install a C compiler. The package links
`target/release/libricemath_diamond_capi.a` with `dl`, `pthread` and `m`.
Its 23 numerical functions use the pure Go function names with concrete `float64`
arguments; append `F32` for `float32`. They share `diamond.Complex[T]`,
`diamond.Bounds[T]` and the Go error types. Each call owns its error record.
The package doc lists the 14 pure-Go-only functions. With `CGO_ENABLED=0`, only
the package documentation builds; the pure Go API remains available on all five
cross-build targets checked by the gate.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`,
with `GOMAXPROCS=2`, on Intel Xeon CPU E5-2650 v4 @ 2.20GHz:

| Benchmark | Pure Go ns/op | cgo ns/op |
|---|---:|---:|
| UnitaryDiscriminationFromPhases | 2498 | 26663 |
| ChoiFromKraus | 2078 | 5177 |

Each benchmark uses the first good fixture row. A single iteration includes cold
call overhead, so these numbers describe that run, not steady-state throughput.
Choose pure Go by default for easy deployment, cross builds and the complete API.
Choose cgo when the exact Rust computation is required and the static library and
C toolchain are available. Agreement tests check both precisions against every
shared fixture and compare results within twice the oracle bound; bit equality
is not guaranteed between Go math and Rust libm.
