package diamond

// Complex is Re + i Im, with parts in the caller's units; it performs no validation.
type Complex[T Float] struct {
	Re T // Real part, in the caller's units.
	Im T // Imaginary part, in the caller's units.
}

// NewComplex returns re + i im in the input units; it reports no errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// ComplexReal returns re + i 0 in the input units; it reports no errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, 0) }

// ComplexZero returns 0 + i 0, the additive identity; it reports no errors.
func ComplexZero[T Float]() Complex[T] { return ComplexReal(T(0)) }

// ComplexOne returns 1 + i 0, the dimensionless multiplicative identity; no errors.
func ComplexOne[T Float]() Complex[T] { return ComplexReal(T(1)) }

// Conj returns Re - i Im in the input units; it reports no errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re^2 + Im^2 in squared input units; overflow yields infinity, no errors.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im) in the input units; it reports no errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re s, Im s) in the product units; it reports no errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(T(z.Re*s), T(z.Im*s)) }

// IsFinite reports whether both parts are finite; dimensionless, no errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Add returns z + q in their shared units; it reports no errors.
func (z Complex[T]) Add(q Complex[T]) Complex[T] { return NewComplex(z.Re+q.Re, z.Im+q.Im) }

// Sub returns z - q in their shared units; it reports no errors.
func (z Complex[T]) Sub(q Complex[T]) Complex[T] { return NewComplex(z.Re-q.Re, z.Im-q.Im) }

// Mul returns (Re q.Re - Im q.Im) + i (Re q.Im + Im q.Re) in product units; no errors.
func (z Complex[T]) Mul(q Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*q.Re)-T(z.Im*q.Im), T(z.Re*q.Im)+T(z.Im*q.Re))
}

// Neg returns -Re - i Im in the input units; it reports no errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
