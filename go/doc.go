// Package diamond calculates diamond-norm distances and bounds for quantum channels.
//
// It is a port of the Rust crate ricemath-diamond. It needs no SDP solver.
// Diamond norms are unnormalized: channel distances range from 0 to 2.
// Probabilities and fidelities range from 0 to 1. Phases are in radians.
//
// The package is pure Go. It uses the standard library only.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Choose the precision from the
// input or with a type argument, for example HermitianEigenvalues[float32].
// [Complex] holds a complex number with the fields Re and Im.
// [Bounds] holds the fields Lower and Upper of a diamond-norm bound.
// [MaxDim] is the largest matrix side length. [Version] is the library version.
//
// Matrices are row-major slices of [Complex]. The caller supplies the output
// slices. The functions do not allocate result storage.
//
// # Errors
//
// A function that can fail returns an error. A nil error means success.
// [InvalidInputError] reports a bad argument. [NoValueError] reports a
// calculation that has no value. Use errors.Is with [ErrInvalidInput] or
// [ErrNoValue] to find the kind. Use errors.As to read the fields.
//
// # Examples
//
// The Example functions of this package show how to call it. The file
// docs/go.md in the repository lists every function.
package diamond
