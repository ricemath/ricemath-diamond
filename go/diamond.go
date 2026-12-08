// Package diamond ports the Rust crate ricemath-diamond in this repository:
// diamond-norm distances and bounds for quantum channels, without an SDP solver.
// Diamond norms are unnormalized (channel distances range from 0 to 2),
// probabilities and fidelities range from 0 to 1, and phases are in radians.
package diamond

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float is the set of supported floating-point types, including named types.
type Float interface{ ~float32 | ~float64 }
