package diamond

import "math"

// Abs and floor are exact, and sqrt is correctly rounded, including the
// float32 conversion. Frexp is exact; Ldexp rounds only at range boundaries.
// The other math wrappers use Go algorithms rather than Rust libm, computing
// float32 inputs in float64 before rounding; agreement uses fixture tolerances,
// not a promise of identical bits for those transcendental functions.
func is32[T Float]() bool { return T(16777216)+1 == T(16777216) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return fromF64[T](float64(v)) }
func fromUsize[T Float](v uint64) T {
	if v > math.MaxUint32 {
		return T(math.Inf(1))
	}
	return fromU32[T](uint32(v))
}
func toF64[T Float](v T) float64 { return float64(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func abs[T Float](x T) T              { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T             { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T         { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T              { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T               { return T(math.Log(float64(x))) }
func log2[T Float](x T) T             { return T(math.Log2(float64(x))) }
func powf[T Float](x, y T) T          { return T(math.Pow(float64(x), float64(y))) }
func sin[T Float](x T) T              { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T              { return T(math.Cos(float64(x))) }
func floor[T Float](x T) T            { return T(math.Floor(float64(x))) }
func exponent[T Float](x T) int       { _, e := math.Frexp(float64(x)); return e }
func scalePow2[T Float](x T, n int) T { return T(math.Ldexp(float64(x), n)) }
func isNaN[T Float](x T) bool         { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool      { return !isNaN(x) && !math.IsInf(float64(x), 0) }

const physicalTol = 1.0 / 4096.0

func checkDim(name string, d int) error {
	if d >= 1 && d <= MaxDim {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be in 1 ..= MAX_DIM"}
}

func checkValues[T Float](name string, values []Complex[T], length int) error {
	if len(values) != length {
		return &InvalidInputError{Name: name, Reason: "has the wrong length"}
	}
	for _, z := range values {
		if !z.IsFinite() {
			return &InvalidInputError{Name: name, Reason: "each entry must be finite"}
		}
	}
	return nil
}

func checkHermitian[T Float](name string, d int, a []Complex[T]) error {
	if err := checkValues(name, a, d*d); err != nil {
		return err
	}
	m := T(0)
	for _, z := range a {
		m = fmax(fmax(m, abs(z.Re)), abs(z.Im))
	}
	tol := T(fromU32[T](64)*epsilon[T]()) * m
	for i := 0; i < d; i++ {
		if abs(a[i*d+i].Im) > tol {
			return &InvalidInputError{Name: name, Reason: "must be Hermitian (the diagonal is not real)"}
		}
		for j := 0; j < i; j++ {
			e := a[i*d+j].Sub(a[j*d+i].Conj())
			if abs(e.Re) > tol || abs(e.Im) > tol {
				return &InvalidInputError{Name: name, Reason: "must be Hermitian"}
			}
		}
	}
	return nil
}

func checkUnitary[T Float](name string, d int, u []Complex[T]) error {
	if err := checkValues(name, u, d*d); err != nil {
		return err
	}
	tol := fromF64[T](physicalTol)
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			s := ComplexZero[T]()
			for k := 0; k < d; k++ {
				s = s.Add(u[k*d+i].Conj().Mul(u[k*d+j]))
			}
			if i == j {
				s = s.Sub(ComplexOne[T]())
			}
			m := s.Abs()
			if isNaN(m) || m > tol {
				return &InvalidInputError{Name: name, Reason: "must be unitary"}
			}
		}
	}
	return nil
}

func checkRoom(name string, length, need int) error {
	if length >= need {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "is too short"}
}
