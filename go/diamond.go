package diamond

// Version is the library version, matching the Rust crate.
const Version = "0.2.0"

// Float is the set of supported floating-point types, including named types.
type Float interface{ ~float32 | ~float64 }
