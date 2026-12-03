package diamond

// DiamondLowerAt returns ||(sqrt(sigma) ⊗ I) J (sqrt(sigma) ⊗ I)||_1,
// dimensionless for channel differences. InvalidInputError checks d_in, d_out
// in 1..MaxDim and product <=MaxDim, Hermitian j, then Hermitian sigma with
// trace 1 within 2^-12 and no eigenvalue below -8*dIn*eps*max|lambda|.
// NoValueError reports eigen nonconvergence. J is input-first, row-major.
func DiamondLowerAt[T Float](dIn, dOut int, j, sigma []Complex[T]) (T, error) {
	d, err := checkWitnessChoi(dIn, dOut, j)
	if err != nil {
		return 0, err
	}
	if err := checkHermitian("sigma", dIn, sigma); err != nil {
		return 0, err
	}
	trace := T(0)
	for i := 0; i < dIn; i++ {
		trace += sigma[i*dIn+i].Re
	}
	if abs(trace-1) > T(physicalTol) {
		return 0, &InvalidInputError{Name: "sigma", Reason: "must have trace 1"}
	}
	var root [MaxDim * MaxDim]Complex[T]
	if err := witnessRoot(dIn, sigma, root[:]); err != nil {
		return 0, err
	}
	var temp, output [MaxDim * MaxDim]Complex[T]
	for i := 0; i < dIn; i++ {
		for a := 0; a < dOut; a++ {
			for y := 0; y < d; y++ {
				s := ComplexZero[T]()
				for k := 0; k < dIn; k++ {
					s = s.Add(root[i*dIn+k].Mul(hermAt(j, d, k*dOut+a, y)))
				}
				temp[(i*dOut+a)*d+y] = s
			}
		}
	}
	for x := 0; x < d; x++ {
		for k := 0; k < dIn; k++ {
			for b := 0; b < dOut; b++ {
				s := ComplexZero[T]()
				for l := 0; l < dIn; l++ {
					s = s.Add(temp[x*d+l*dOut+b].Mul(root[l*dIn+k]))
				}
				output[x*d+k*dOut+b] = s
			}
		}
	}
	return traceLower(d, output[:])
}

func witnessRoot[T Float](d int, sigma, root []Complex[T]) error {
	var values [MaxDim]T
	var vectors, work [MaxDim * MaxDim]Complex[T]
	if err := eigenLower(d, sigma, values[:d], vectors[:], work[:]); err != nil {
		return err
	}
	top := T(0)
	for _, v := range values[:d] {
		top = fmax(top, abs(v))
	}
	c := cutoff(d, top)
	for i, v := range values[:d] {
		if v < -c {
			return &InvalidInputError{Name: "sigma", Reason: "has a negative eigenvalue"}
		}
		values[i] = 0
		if v > c {
			values[i] = sqrt(v)
		}
	}
	spectralMatrix(d, vectors[:], values[:], root)
	return nil
}

// DiamondLowerProduct returns ||Phi(|ket><ket|)||_1 by contracting input-first
// J[(i,a),(k,b)] with ket[i]*conj(ket[k]); dimensionless for channel differences.
// InvalidInputError checks d_in, d_out in 1..MaxDim and product <=MaxDim,
// Hermitian j, then finite ket of length dIn and squared norm 1 within 2^-12.
// NoValueError reports eigen nonconvergence. Matrices are row-major.
func DiamondLowerProduct[T Float](dIn, dOut int, j, ket []Complex[T]) (T, error) {
	d, err := checkWitnessChoi(dIn, dOut, j)
	if err != nil {
		return 0, err
	}
	if err := checkValues("ket", ket, dIn); err != nil {
		return 0, err
	}
	norm := T(0)
	for _, z := range ket {
		norm += z.NormSqr()
	}
	if abs(norm-1) > T(physicalTol) {
		return 0, &InvalidInputError{Name: "ket", Reason: "must have norm 1"}
	}
	var output [MaxDim * MaxDim]Complex[T]
	for a := 0; a < dOut; a++ {
		for b := 0; b < dOut; b++ {
			s := ComplexZero[T]()
			for i := 0; i < dIn; i++ {
				for k := 0; k < dIn; k++ {
					s = s.Add(ket[i].Mul(ket[k].Conj()).Mul(hermAt(j, d, i*dOut+a, k*dOut+b)))
				}
			}
			output[a*dOut+b] = s
		}
	}
	return traceLower(dOut, output[:])
}

func checkWitnessChoi[T Float](dIn, dOut int, j []Complex[T]) (int, error) {
	d, err := checkMapDims(dIn, dOut)
	if err != nil {
		return 0, err
	}
	if err := checkHermitian("j", d, j); err != nil {
		return 0, err
	}
	return d, nil
}
