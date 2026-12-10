// Package diamondcgo provides Rust results through the optional cgo C library.
// Build the release static library in target/release before using this package;
// it requires cgo and a C compiler. The pure Go package diamond is the default.
// Wrappers share diamond.Complex, diamond.Bounds and its error types.
// Unsuffixed functions use float64; F32 functions use float32.
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
//
// Calls require separate input and output storage, as in the C API.
//
// The C ABI covers 23 numerical functions in each precision. These functions
// remain available only in diamond: SchattenNorm, StateFidelity, WeylChannelDiamond,
// DephasingDiamond, WeylChannelChoi, PauliTransferMatrix, ProcessFidelity, Unitarity,
// UnitaryDiamondCopiesFromPhases, UnitaryDiscriminationCopiesFromPhases,
// CopiesForPerfectDiscrimination, PauliChannelDiscrimination, DepolarizingDiscrimination,
// QubitPtmDiscrimination.
package diamondcgo
