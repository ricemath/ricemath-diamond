package diamond

// MaxDim is the largest matrix dimension d; a Choi matrix requires d_in d_out <= 16.
const MaxDim = 16

// Bounds is the Rust DiamondBounds. It encloses a dimensionless diamond norm: Lower <= norm <= Upper.
// The zero value has both bounds zero. Fields are stored without validation or errors.
type Bounds[T Float] struct {
	Lower T // Lower bound ||J||_1 / d_in (maximally entangled input).
	Upper T // Upper bound lambda_max(Tr_out |J|).
}
