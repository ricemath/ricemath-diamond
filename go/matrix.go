package diamond

// get returns zero outside the checked slice.
func get[T any](a []T, i int) T {
	if i >= 0 && i < len(a) {
		return a[i]
	}
	var zero T
	return zero
}

// set has no effect outside the checked slice.
func set[T any](a []T, i int, v T) {
	if i >= 0 && i < len(a) {
		a[i] = v
	}
}
func getReal[T Float](a []T, i int) T    { return get(a, i) }
func setReal[T Float](a []T, i int, v T) { set(a, i, v) }

// hermAt reads the lower triangle and real diagonal; the upper triangle is conjugated.
func hermAt[T Float](a []Complex[T], d, i, j int) Complex[T] {
	if i > j {
		return get(a, i*d+j)
	}
	if i < j {
		return get(a, j*d+i).Conj()
	}
	return ComplexReal(get(a, i*d+i).Re)
}

func prefixMut[X any](name string, a []X, n int) ([]X, error) {
	if n < 0 {
		return nil, &InvalidInputError{Name: name, Reason: "is too short"}
	}
	if err := checkRoom(name, len(a), n); err != nil {
		return nil, err
	}
	return a[:n], nil
}
