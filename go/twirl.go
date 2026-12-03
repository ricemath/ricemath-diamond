package diamond

// PauliTwirl writes dimensionless p_P = <<P|J|P>>/d^2, d = 2^n, in base-4 I,X,Y,Z order.
// J is input-first, unnormalized (trace d for a channel); positivity and trace preservation are assumed.
// InvalidInputError checks n (1..2), j (d^4 finite Hermitian entries), then out (at least 4^n; tail unchanged).
func PauliTwirl[T Float](n int, j []Complex[T], out []T) error {
	dim, err := checkTwirl(n, j)
	if err != nil {
		return err
	}
	if err := checkRoom("out", len(out), dim); err != nil {
		return err
	}
	d := 1 << n
	for m := 0; m < dim; m++ {
		var v [MaxDim]Complex[T]
		for i := 0; i < d; i++ {
			for a := 0; a < d; a++ {
				v[i*d+a] = pauliAt[T](n, m, a, i)
			}
		}
		s := ComplexZero[T]()
		for x := 0; x < dim; x++ {
			left := v[x].Conj()
			for y := 0; y < dim; y++ {
				s = s.Add(left.Mul(hermAt(j, dim, x, y).Mul(v[y])))
			}
		}
		out[m] = s.Re / T(dim)
	}
	return nil
}

// AverageGateFidelity returns dimensionless (d F_pro + 1)/(d + 1) against identity.
// J uses the input-first unnormalized convention; trace preservation is assumed.
// InvalidInputError checks d (1..4), then j (d^4 finite Hermitian entries).
func AverageGateFidelity[T Float](d int, j []Complex[T]) (T, error) {
	pro, err := ProcessFidelity(d, j)
	if err != nil {
		return 0, err
	}
	return (T(T(d)*pro) + 1) / (T(d) + 1), nil
}

// PauliTransferMatrix writes dimensionless R_pq = re Tr(P_p Phi(P_q))/d, d = 2^n.
// R is row-major in base-4 I,X,Y,Z order; J is input-first, trace d for a channel.
// InvalidInputError checks n (1..2), j (d^4 finite Hermitian entries), then out (at least 16^n; tail unchanged).
func PauliTransferMatrix[T Float](n int, j []Complex[T], out []T) error {
	dim, err := checkTwirl(n, j)
	if err != nil {
		return err
	}
	if err := checkRoom("out", len(out), dim*dim); err != nil {
		return err
	}
	fillPTM(n, j, out)
	return nil
}

// ProcessFidelity returns dimensionless F_pro = sum_ik re J[(id+i),(kd+k)]/d^2 against identity.
// J is input-first and unnormalized; trace preservation is assumed.
// InvalidInputError checks d (1..4), then j (d^4 finite Hermitian entries).
func ProcessFidelity[T Float](d int, j []Complex[T]) (T, error) {
	if d < 1 || d > 4 {
		return 0, &InvalidInputError{Name: "d", Reason: "must be in 1 ..= 4"}
	}
	dim := d * d
	if err := checkHermitian("j", dim, j); err != nil {
		return 0, err
	}
	s := T(0)
	for i := 0; i < d; i++ {
		for k := 0; k < d; k++ {
			s += hermAt(j, dim, i*d+i, k*d+k).Re
		}
	}
	return s / T(dim), nil
}

// Unitarity returns dimensionless sum_{p,q>=1} R_pq^2/(d^2-1), d = 2^n.
// J is input-first and unnormalized; trace preservation is assumed, not checked.
// InvalidInputError checks n (1..2), then j (d^4 finite Hermitian entries).
func Unitarity[T Float](n int, j []Complex[T]) (T, error) {
	dim, err := checkTwirl(n, j)
	if err != nil {
		return 0, err
	}
	var r [MaxDim * MaxDim]T
	fillPTM(n, j, r[:])
	s := T(0)
	for p := 1; p < dim; p++ {
		for q := 1; q < dim; q++ {
			v := r[p*dim+q]
			s = T(v*v) + s
		}
	}
	return s / T(dim-1), nil
}

func checkTwirl[T Float](n int, j []Complex[T]) (int, error) {
	if n < 1 || n > 2 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be in 1 ..= 2"}
	}
	dim := 1 << (2 * n)
	return dim, checkHermitian("j", dim, j)
}

func fillPTM[T Float](n int, j []Complex[T], out []T) {
	d := 1 << n
	dim := d * d
	for p := 0; p < dim; p++ {
		for q := 0; q < dim; q++ {
			s := ComplexZero[T]()
			for i := 0; i < d; i++ {
				for c := 0; c < d; c++ {
					pq := pauliAt[T](n, q, i, c)
					for a := 0; a < d; a++ {
						for b := 0; b < d; b++ {
							pp := pauliAt[T](n, p, b, a)
							s = s.Add(pq.Mul(pp).Mul(hermAt(j, dim, i*d+a, c*d+b)))
						}
					}
				}
			}
			out[p*dim+q] = s.Re / T(d)
		}
	}
}

func pauliAt[T Float](n, m, row, col int) Complex[T] {
	prod := ComplexOne[T]()
	for q := 0; q < n; q++ {
		shift := n - 1 - q
		prod = prod.Mul(pauliEntry[T]((m>>(shift*2))&3, (row>>shift)&1, (col>>shift)&1))
	}
	return prod
}

func pauliEntry[T Float](kind, row, col int) Complex[T] {
	switch {
	case (kind == 0 || kind == 3) && row == 0 && col == 0,
		kind == 0 && row == 1 && col == 1,
		kind == 1 && row != col:
		return ComplexOne[T]()
	case kind == 2 && row == 0 && col == 1:
		return NewComplex(T(0), T(-1))
	case kind == 2 && row == 1 && col == 0:
		return NewComplex(T(0), T(1))
	case kind == 3 && row == 1 && col == 1:
		return ComplexReal(T(-1))
	default:
		return ComplexZero[T]()
	}
}
