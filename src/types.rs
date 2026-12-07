//! The shared types of the function modules: the largest dimension and the pair of diamond-norm
//! bounds.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition.

/// The largest dimension of a matrix that a function accepts: `d x d` complex entries, with
/// `d <= 16`. A Choi matrix of a map from dimension `d_in` to dimension `d_out` is
/// `(d_in d_out) x (d_in d_out)`, so `d_in d_out <= 16` (a two-qubit channel, or a qubit to
/// a ququart). The functions keep their work matrices on the stack (`MAX_DIM^2` entries).
///
/// Units, range and layout: a count of rows (no units), value 16; a matrix argument of dimension
/// `d` has `d * d` row-major entries with `d` in `1..=MAX_DIM`.
pub const MAX_DIM: usize = 16;

/// A lower and an upper bound of a diamond norm.
///
/// `lower <= ||Phi||_diamond <= upper` for the map `Phi` of the inputs (`PLAN.md`, section
/// "Bounds"). When `upper - lower` is at most the stated accuracy of the two values, the bounds
/// give the diamond norm itself.
///
/// Units, range and layout: `lower` and `upper` are in the units of the diamond norm of the inputs
/// (dimensionless for channel differences), with `0 <= lower <= upper` for valid inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiamondBounds<T> {
    /// The lower bound `||J||_1 / d_in` (the maximally entangled input).
    pub lower: T,
    /// The upper bound `lambda_max(Tr_out |J|)`.
    pub upper: T,
}

#[cfg(test)]
mod tests {
    use super::{DiamondBounds, MAX_DIM};

    #[test]
    fn types() {
        assert_eq!(MAX_DIM, 16);
        let b = DiamondBounds {
            lower: 1.0_f64,
            upper: 2.0,
        };
        assert!(b.lower < b.upper);
        assert_eq!(DiamondBounds::<f32>::default().upper.to_bits(), 0);
    }
}
