package diamond

// HermitianEigenvalues writes ascending lambda with A v = lambda v into values[:d].
// Values have the units of a; unused output entries remain unchanged.
// InvalidInputError names d, a, or values, checked in that order. NoValueError
// reports Jacobi nonconvergence. Only the lower triangle is used after validation.
func HermitianEigenvalues[T Float](d int, a []Complex[T], values []T) error {
	if err := checkEigen(d, a, values); err != nil {
		return err
	}
	var work [MaxDim * MaxDim]Complex[T]
	return eigenLower(d, a, values, nil, work[:])
}

// HermitianEigen writes ascending lambda and column eigenvectors V, A V = V diag(lambda).
// Eigenvalues have the units of a; vectors are dimensionless, row-major and orthonormal.
// Unused output entries remain unchanged. InvalidInputError names d, a, values,
// or vectors in signature order; NoValueError reports Jacobi nonconvergence.
func HermitianEigen[T Float](d int, a []Complex[T], values []T, vectors []Complex[T]) error {
	if err := checkEigen(d, a, values); err != nil {
		return err
	}
	if err := checkRoom("vectors", len(vectors), d*d); err != nil {
		return err
	}
	var work [MaxDim * MaxDim]Complex[T]
	return eigenLower(d, a, values, vectors, work[:])
}

func checkEigen[T Float](d int, a []Complex[T], values []T) error {
	if err := checkDim("d", d); err != nil {
		return err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return err
	}
	return checkRoom("values", len(values), d)
}

// PsdSqrt writes R = V sqrt(diag(lambda)) V†, with R R = a, into out[:d*d].
// Output units are square roots of input units. Unused output entries are unchanged.
// InvalidInputError names d, a, or out in signature order, then a for eigenvalues
// below -8*d*eps*max|lambda|. Values within that cutoff count as zero.
// NoValueError reports Jacobi nonconvergence.
func PsdSqrt[T Float](d int, a []Complex[T], out []Complex[T]) error {
	if err := checkDim("d", d); err != nil {
		return err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), d*d); err != nil {
		return err
	}
	var work, vectors [MaxDim * MaxDim]Complex[T]
	var values [MaxDim]T
	if err := eigenLower(d, a, values[:d], vectors[:], work[:]); err != nil {
		return err
	}
	top := T(0)
	for _, v := range values[:d] {
		top = fmax(top, abs(v))
	}
	c := cutoff(d, top)
	for k, v := range values[:d] {
		if v < -c {
			return &InvalidInputError{Name: "a", Reason: "has a negative eigenvalue"}
		}
		values[k] = 0
		if v > c {
			values[k] = sqrt(v)
		}
	}
	spectralMatrix(d, vectors[:], values[:], out)
	return nil
}
func cutoff[T Float](d int, top T) T { return T(T(8*d)*epsilon[T]()) * top }

// spectralMatrix reconstructs V diag(values) V† in ascending column order.
func spectralMatrix[T Float](d int, vectors []Complex[T], values []T, out []Complex[T]) {
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			s := ComplexZero[T]()
			for k := 0; k < d; k++ {
				s = s.Add(vectors[i*d+k].Mul(vectors[j*d+k].Conj()).Scale(values[k]))
			}
			out[i*d+j] = s
		}
	}
}

// eigenLower assumes validated dimensions and reads only the lower triangle.
func eigenLower[T Float](d int, a []Complex[T], values []T, vectors, work []Complex[T]) error {
	m := T(0)
	for i := 0; i < d; i++ {
		for j := 0; j <= i; j++ {
			z := a[i*d+j]
			m = fmax(fmax(m, abs(z.Re)), abs(z.Im))
		}
	}
	if vectors != nil {
		for i := 0; i < d; i++ {
			for j := 0; j < d; j++ {
				vectors[i*d+j] = ComplexZero[T]()
				if i == j {
					vectors[i*d+j] = ComplexOne[T]()
				}
			}
		}
	}
	if m <= 0 {
		for i := 0; i < d; i++ {
			values[i] = 0
		}
		return nil
	}
	e := exponent(m)
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			z := hermAt(a, d, i, j)
			work[i*d+j] = NewComplex(scalePow2(z.Re, -e), scalePow2(z.Im, -e))
		}
	}
	if err := eigenIterate(d, work, vectors); err != nil {
		return err
	}
	for i := 0; i < d; i++ {
		values[i] = scalePow2(work[i*d+i].Re, e)
	}
	eigenSort(d, values, vectors)
	return nil
}

func eigenIterate[T Float](d int, w, vectors []Complex[T]) error {
	fro2 := T(0)
	for _, z := range w {
		fro2 += z.NormSqr()
	}
	tol := T(epsilon[T]()*epsilon[T]()) * fro2
	for sweep := 0; ; sweep++ {
		off2 := T(0)
		for i := 0; i < d; i++ {
			for j := 0; j < d; j++ {
				if i != j {
					off2 += w[i*d+j].NormSqr()
				}
			}
		}
		if off2 <= tol {
			return nil
		}
		if sweep == 64 {
			return &NoValueError{Reason: "the Jacobi iteration did not converge"}
		}
		for p := 0; p < d; p++ {
			for q := p + 1; q < d; q++ {
				eigenRotate(d, w, vectors, p, q)
			}
		}
	}
}

func eigenRotate[T Float](d int, w, vectors []Complex[T], p, q int) {
	apq := w[p*d+q]
	g := apq.Abs()
	if g <= 0 {
		return
	}
	app, aqq := w[p*d+p].Re, w[q*d+q].Re
	tau := (aqq - app) / (g + g)
	t := T(1) / (abs(tau) + sqrt(T(1)+T(tau*tau)))
	if tau < 0 {
		t = -t
	}
	c := T(1) / sqrt(T(1)+T(t*t))
	s := t * c
	h := NewComplex(apq.Re/g, -(apq.Im / g))
	tg := t * g
	for r := 0; r < d; r++ {
		if r == p || r == q {
			continue
		}
		x, y := w[r*d+p], h.Mul(w[r*d+q])
		xn, yn := x.Scale(c).Sub(y.Scale(s)), x.Scale(s).Add(y.Scale(c))
		w[r*d+p], w[r*d+q] = xn, yn
		w[p*d+r], w[q*d+r] = xn.Conj(), yn.Conj()
	}
	w[p*d+p], w[q*d+q] = ComplexReal(app-tg), ComplexReal(aqq+tg)
	w[p*d+q], w[q*d+p] = ComplexZero[T](), ComplexZero[T]()
	if vectors != nil {
		for r := 0; r < d; r++ {
			x, y := vectors[r*d+p], h.Mul(vectors[r*d+q])
			vectors[r*d+p], vectors[r*d+q] = x.Scale(c).Sub(y.Scale(s)), x.Scale(s).Add(y.Scale(c))
		}
	}
}

func eigenSort[T Float](d int, values []T, vectors []Complex[T]) {
	for i := 1; i < d; i++ {
		for j := i; j > 0 && values[j-1] > values[j]; j-- {
			values[j-1], values[j] = values[j], values[j-1]
			if vectors != nil {
				for r := 0; r < d; r++ {
					vectors[r*d+j-1], vectors[r*d+j] = vectors[r*d+j], vectors[r*d+j-1]
				}
			}
		}
	}
}
