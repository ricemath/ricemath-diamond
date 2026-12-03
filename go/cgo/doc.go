// Package diamondcgo provides Rust results through the optional cgo C library.
// Build the release static library in target/release before using this package;
// it requires cgo and a C compiler. The pure Go package diamond is the default.
// Wrappers use diamond.Complex, diamond.Bounds, diamond.InvalidInputError and
// diamond.NoValueError. Unsuffixed functions use float64; F32 functions use float32.
// Calls require separate input and output storage, as in the C API.
//
// The C ABI covers 23 numerical functions in each precision. These functions
// remain available only in diamond: SchattenNorm, StateFidelity, WeylChannelDiamond,
// DephasingDiamond, WeylChannelChoi, PauliTransferMatrix, ProcessFidelity, Unitarity,
// UnitaryDiamondCopiesFromPhases, UnitaryDiscriminationCopiesFromPhases,
// CopiesForPerfectDiscrimination, PauliChannelDiscrimination,
// DepolarizingDiscrimination and QubitPtmDiscrimination.
package diamondcgo
