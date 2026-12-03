package diamond

// TraceNorm returns sum |lambda| for Hermitian a, in the units of a.
// InvalidInputError names d then a; NoValueError reports Jacobi nonconvergence.
func TraceNorm[T Float](d int, a []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return 0, err
	}
	return traceLower(d, a)
}

// OperatorNorm returns max |lambda| for Hermitian a, in the units of a.
// InvalidInputError names d then a; NoValueError reports Jacobi nonconvergence.
func OperatorNorm[T Float](d int, a []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return 0, err
	}
	var values [MaxDim]T
	var work [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, a, values[:d], nil, work[:d*d]); err != nil {
		return 0, err
	}
	return fmax(abs(values[0]), abs(values[d-1])), nil
}

// HelstromSuccess returns min(1,(1+||prior*rho-(1-prior)*sigma||_1)/2), a probability.
// States need only be Hermitian; positivity and trace are not checked.
// InvalidInputError names d, prior (finite in [0,1]), rho, then sigma.
// NoValueError reports Jacobi nonconvergence.
func HelstromSuccess[T Float](d int, prior T, rho, sigma []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if !isFinite(prior) || prior < 0 || prior > 1 {
		return 0, &InvalidInputError{Name: "prior", Reason: "must be finite and in [0, 1]"}
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkHermitian("sigma", d, sigma); err != nil {
		return 0, err
	}
	var m [MaxDim * MaxDim]Complex[T]
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			m[i*d+j] = hermAt(rho, d, i, j).Scale(prior).Sub(hermAt(sigma, d, i, j).Scale(1 - prior))
		}
	}
	v, err := traceLower(d, m[:d*d])
	if err != nil {
		return 0, err
	}
	return fmin(T(1), (1+v)*T(0.5)), nil
}

// SchattenNorm returns (sum |lambda|^p)^(1/p), in the units of Hermitian a.
// Scaling by max |lambda| avoids intermediate overflow.
// InvalidInputError names d, a, then p (finite and >=1); NoValueError reports nonconvergence.
func SchattenNorm[T Float](d int, a []Complex[T], p T) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkHermitian("a", d, a); err != nil {
		return 0, err
	}
	if !isFinite(p) || p < 1 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be finite and at least 1"}
	}
	var values [MaxDim]T
	var work [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, a, values[:d], nil, work[:d*d]); err != nil {
		return 0, err
	}
	top := fmax(abs(values[0]), abs(values[d-1]))
	if top <= 0 {
		return 0, nil
	}
	s := T(0)
	for _, v := range values[:d] {
		s += powf(abs(v)/top, p)
	}
	return top * powf(s, 1/p), nil
}

// StateFidelity returns (Tr sqrt(sqrt(rho)*sigma*sqrt(rho)))^2, dimensionless and unclamped.
// InvalidInputError names d, rho, sigma for Hermiticity, then rho, sigma for unit trace,
// then rho or sigma for eigenvalues below -8*d*eps*max|lambda|.
// Small rho eigenvalues count as zero; NoValueError reports Jacobi nonconvergence.
func StateFidelity[T Float](d int, rho, sigma []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkHermitian("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkHermitian("sigma", d, sigma); err != nil {
		return 0, err
	}
	if err := checkTrace("rho", d, rho); err != nil {
		return 0, err
	}
	if err := checkTrace("sigma", d, sigma); err != nil {
		return 0, err
	}
	var values [MaxDim]T
	var va, vb, vc [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, rho, values[:d], va[:d*d], vb[:d*d]); err != nil {
		return 0, err
	}
	c := cutoff(d, topModulus(values[:d]))
	for k, v := range values[:d] {
		if v < -c {
			return 0, &InvalidInputError{Name: "rho", Reason: "has a negative eigenvalue"}
		}
		values[k] = 0
		if v > c {
			values[k] = sqrt(v)
		}
	}
	spectralMatrix(d, va[:], values[:], vb[:])
	fidelityMultiply(d, sigma, vb[:], va[:], true)
	fidelityMultiply(d, vb[:], va[:], vc[:], false)
	if err := eigenLower(d, vc[:d*d], values[:d], nil, vb[:d*d]); err != nil {
		return 0, err
	}
	c = cutoff(d, topModulus(values[:d]))
	sum := T(0)
	for _, mu := range values[:d] {
		if mu < -c {
			return 0, &InvalidInputError{Name: "sigma", Reason: "has a negative eigenvalue"}
		}
		sum += sqrt(fmax(mu, T(0)))
	}
	return sum * sum, nil
}

func topModulus[T Float](values []T) T {
	top := T(0)
	for _, v := range values {
		top = fmax(top, abs(v))
	}
	return top
}

func checkTrace[T Float](name string, d int, a []Complex[T]) error {
	tr := T(0)
	for i := 0; i < d; i++ {
		tr += a[i*d+i].Re
	}
	if abs(tr-1) > T(physicalTol) {
		return &InvalidInputError{Name: name, Reason: "must have trace 1"}
	}
	return nil
}

func traceLower[T Float](d int, a []Complex[T]) (T, error) {
	var values [MaxDim]T
	var work [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, a, values[:d], nil, work[:d*d]); err != nil {
		return 0, err
	}
	s := T(0)
	for _, v := range values[:d] {
		s += abs(v)
	}
	return s, nil
}

// fidelityMultiply preserves the lower-triangle convention for the state input.
func fidelityMultiply[T Float](d int, a, b, out []Complex[T], hermitian bool) {
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			s := ComplexZero[T]()
			for k := 0; k < d; k++ {
				v := a[i*d+k]
				if hermitian {
					v = hermAt(a, d, i, k)
				}
				s = s.Add(v.Mul(b[k*d+j]))
			}
			out[i*d+j] = s
		}
	}
}
