package diamond

// NewDiamondBounds encloses the diamond norm of a Hermiticity-preserving map by
// ||J||_1/dIn and max(lambda_max(Tr_out |J|), lower), both dimensionless.
// J is an unnormalized, input-first, row-major Hermitian Choi matrix.
// InvalidInputError names d_in, d_out (also for product > MaxDim), or j,
// checked in that order. NoValueError reports Jacobi nonconvergence.
func NewDiamondBounds[T Float](dIn, dOut int, j []Complex[T]) (Bounds[T], error) {
	d, err := checkMapDims(dIn, dOut)
	if err != nil {
		return Bounds[T]{}, err
	}
	if err := checkHermitian("j", d, j); err != nil {
		return Bounds[T]{}, err
	}
	var m [MaxDim * MaxDim]Complex[T]
	for x := 0; x < d; x++ {
		for y := 0; y < d; y++ {
			m[x*d+y] = hermAt(j, d, x, y)
		}
	}
	return channelBounds(dIn, dOut, m[:])
}

// DistanceBounds encloses the dimensionless diamond distance using J = J1-J2:
// lower = ||J||_1/dIn, upper = max(lambda_max(Tr_out |J|), lower).
// Inputs are unnormalized, input-first Choi matrices; positivity and trace
// preservation are not checked. InvalidInputError names d_in, d_out (also
// for product > MaxDim), j1, or j2 in order. NoValueError reports nonconvergence.
func DistanceBounds[T Float](dIn, dOut int, j1, j2 []Complex[T]) (Bounds[T], error) {
	d, err := checkMapDims(dIn, dOut)
	if err != nil {
		return Bounds[T]{}, err
	}
	if err := checkHermitian("j1", d, j1); err != nil {
		return Bounds[T]{}, err
	}
	if err := checkHermitian("j2", d, j2); err != nil {
		return Bounds[T]{}, err
	}
	var m [MaxDim * MaxDim]Complex[T]
	for x := 0; x < d; x++ {
		for y := 0; y < d; y++ {
			m[x*d+y] = hermAt(j1, d, x, y).Sub(hermAt(j2, d, x, y))
		}
	}
	return channelBounds(dIn, dOut, m[:])
}

func channelBounds[T Float](dIn, dOut int, m []Complex[T]) (Bounds[T], error) {
	d := dIn * dOut
	var values [MaxDim]T
	var vectors, work [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, m, values[:d], vectors[:], work[:d*d]); err != nil {
		return Bounds[T]{}, err
	}
	sum := T(0)
	for k := 0; k < d; k++ {
		values[k] = abs(values[k])
		sum += values[k]
	}
	lower := sum / T(dIn)
	spectralMatrix(d, vectors[:], values[:], m)
	for i := 0; i < dIn; i++ {
		for k := 0; k < dIn; k++ {
			z := ComplexZero[T]()
			for a := 0; a < dOut; a++ {
				z = z.Add(m[(i*dOut+a)*d+k*dOut+a])
			}
			work[i*dIn+k] = z
		}
	}
	if err := eigenLower(dIn, work[:], values[:dIn], nil, m[:dIn*dIn]); err != nil {
		return Bounds[T]{}, err
	}
	return Bounds[T]{Lower: lower, Upper: fmax(values[dIn-1], lower)}, nil
}
