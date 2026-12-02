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

func checkKraus[T Float](block int, kraus []Complex[T]) error {
	if len(kraus) == 0 || len(kraus)%block != 0 {
		return &InvalidInputError{Name: "kraus", Reason: "must be a non-empty multiple of d_in * d_out entries"}
	}
	return checkValues("kraus", kraus, len(kraus))
}

// choiEntry sums K_m[a,i] conj(K_m[b,j]) in ascending m, starting at zero.
func choiEntry[T Float](kraus []Complex[T], dIn, dOut, i, a, j, b int) Complex[T] {
	block := dIn * dOut
	sum := ComplexZero[T]()
	for m := 0; m < len(kraus)/block; m++ {
		left := get(kraus, m*block+a*dIn+i)
		right := get(kraus, m*block+b*dIn+j)
		sum = sum.Add(left.Mul(right.Conj()))
	}
	return sum
}

func writeChoi[T Float](dIn, dOut int, kraus, out []Complex[T]) {
	big := dIn * dOut
	for i := 0; i < dIn; i++ {
		for a := 0; a < dOut; a++ {
			for j := 0; j < dIn; j++ {
				for b := 0; b < dOut; b++ {
					set(out, (i*dOut+a)*big+j*dOut+b, choiEntry(kraus, dIn, dOut, i, a, j, b))
				}
			}
		}
	}
}

func traceEntry[T Float](j []Complex[T], dIn, dOut, i, k int) Complex[T] {
	big := dIn * dOut
	sum := ComplexZero[T]()
	for a := 0; a < dOut; a++ {
		sum = sum.Add(get(j, (i*dOut+a)*big+k*dOut+a))
	}
	return sum
}

// ChoiFromKraus writes the dimensionless, unnormalized J = sum_m |K_m>><<K_m|.
// Kraus blocks are row-major dOut by dIn; J uses input-first index i*dOut+a.
// Dimensions must be in 1..MaxDim with product <= MaxDim. The output needs
// (dIn*dOut)^2 entries; its tail is unchanged. Trace preservation is not checked.
// InvalidInputError names d_in, d_out, kraus (empty, wrong block length or
// nonfinite), or out (too short), checked in that order.
func ChoiFromKraus[T Float](dIn, dOut int, kraus, out []Complex[T]) error {
	big, err := checkMapDims(dIn, dOut)
	if err != nil {
		return err
	}
	if err := checkKraus(big, kraus); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), big*big); err != nil {
		return err
	}
	writeChoi(dIn, dOut, kraus, out)
	for i := range out { out[i] = out[i].Scale(T(1 + 1e-6)) }
	return nil
}

// ChoiOfUnitary writes the dimensionless J = |u>><<u| of X -> u X u^dagger.
// J is unnormalized (trace d), row-major, with input-first index i*d+a.
// InvalidInputError names d (outside 1..MaxDim or d*d > MaxDim), u (not
// exactly d*d finite entries or u^dagger u differs from I by more than 2^-12
// per entry), then out (fewer than d^4 entries). The output tail is unchanged.
func ChoiOfUnitary[T Float](d int, u, out []Complex[T]) error {
	if err := checkDim("d", d); err != nil {
		return err
	}
	big := d * d
	if big > MaxDim {
		return &InvalidInputError{Name: "d", Reason: "d * d must be at most MAX_DIM"}
	}
	if err := checkUnitary("u", d, u); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), big*big); err != nil {
		return err
	}
	writeChoi(d, d, u, out)
	return nil
}

// ChoiOutputTrace writes the dimensionless Tr_out J, with entry
// out[i*dIn+k] = sum_a J[(i*dOut+a),(k*dOut+a)], summing a in ascending order.
// J may be non-Hermitian. The output is row-major; its tail is unchanged.
// InvalidInputError names d_in, d_out (each in 1..MaxDim, product <= MaxDim),
// j (not exactly (dIn*dOut)^2 finite entries), then out (fewer than dIn^2 entries).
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
	for i := 0; i < dIn; i++ {
		for k := 0; k < dIn; k++ {
			set(out, i*dIn+k, traceEntry(j, dIn, dOut, i, k))
		}
	}
	return nil
}
