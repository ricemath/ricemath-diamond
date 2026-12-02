package diamond

func checkMapDims(dIn, dOut int) (int, error) {
	if err := checkDim("d_in", dIn); err != nil {
		return 0, err
	}
	if err := checkDim("d_out", dOut); err != nil {
		return 0, err
	}
	big := dIn * dOut
	if big > MaxDim {
		return 0, &InvalidInputError{Name: "d_out", Reason: "d_in * d_out must be at most MAX_DIM"}
	}
	return big, nil
}

// writeChoi visits input-first rows and columns, summing Kraus blocks in order.
func writeChoi[T Float](dIn, dOut int, kraus, out []Complex[T]) {
	big := dIn * dOut
	for row := 0; row < big; row++ {
		for col := 0; col < big; col++ {
			sum := ComplexZero[T]()
			for m := 0; m < len(kraus)/big; m++ {
				left := get(kraus, m*big+(row%dOut)*dIn+row/dOut)
				right := get(kraus, m*big+(col%dOut)*dIn+col/dOut)
				sum = sum.Add(left.Mul(right.Conj()))
			}
			set(out, row*big+col, sum)
		}
	}
}

// ChoiFromKraus writes dimensionless J = sum_m |K_m>><<K_m|, unnormalized.
// Kraus blocks are row-major dOut by dIn; J has input-first index i*dOut+a.
// InvalidInputError checks d_in, d_out (1..MaxDim, product <= MaxDim), kraus
// (nonempty finite whole blocks), then out (at least (dIn*dOut)^2; tail unchanged).
func ChoiFromKraus[T Float](dIn, dOut int, kraus, out []Complex[T]) error {
	big, err := checkMapDims(dIn, dOut)
	if err != nil {
		return err
	}
	if len(kraus) == 0 || len(kraus)%big != 0 {
		return &InvalidInputError{Name: "kraus", Reason: "must be a non-empty multiple of d_in * d_out entries"}
	}
	if err := checkValues("kraus", kraus, len(kraus)); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), big*big); err != nil {
		return err
	}
	writeChoi(dIn, dOut, kraus, out)
	return nil
}

// ChoiOfUnitary writes dimensionless J = |u>><<u|, trace d, input first.
// InvalidInputError checks d (1..MaxDim, d*d <= MaxDim), u (d*d finite entries,
// u^dagger*u within 2^-12 of I per entry), then out (d^4 entries; tail unchanged).
func ChoiOfUnitary[T Float](d int, u, out []Complex[T]) error {
	if err := checkDim("d", d); err != nil {
		return err
	}
	if d*d > MaxDim {
		return &InvalidInputError{Name: "d", Reason: "d * d must be at most MAX_DIM"}
	}
	if err := checkUnitary("u", d, u); err != nil {
		return err
	}
	return ChoiFromKraus(d, d, u, out)
}

// ChoiOutputTrace writes dimensionless out[i*dIn+k] = sum_a J[i*dOut+a,k*dOut+a].
// InvalidInputError checks d_in, d_out (1..MaxDim, product <= MaxDim), j (exactly
// (dIn*dOut)^2 finite entries), then out (dIn^2 entries; tail unchanged).
func ChoiOutputTrace[T Float](dIn, dOut int, j, out []Complex[T]) error {
	big, err := checkMapDims(dIn, dOut)
	if err != nil {
		return err
	}
	if err := checkValues("j", j, big*big); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), dIn*dIn); err != nil {
		return err
	}
	for n := 0; n < dIn*dIn; n++ {
		i, k := n/dIn, n%dIn
		sum := ComplexZero[T]()
		for a := 0; a < dOut; a++ {
			sum = sum.Add(get(j, (i*dOut+a)*big+k*dOut+a))
		}
		set(out, n, sum)
	}
	return nil
}
