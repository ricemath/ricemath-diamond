package diamond

import "math"

func pauliCount(n int) (int, error) {
	if n < 1 || n > 4 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be in 1..=4"}
	}
	return 1 << (2 * n), nil
}

func checkReals[T Float](name string, a []T, length int) error {
	if len(a) != length {
		return &InvalidInputError{Name: name, Reason: "has the wrong length"}
	}
	for _, v := range a {
		if !isFinite(v) {
			return &InvalidInputError{Name: name, Reason: "each entry must be finite"}
		}
	}
	return nil
}

func checkProbabilities[T Float](name string, a []T, length int) error {
	if err := checkReals(name, a, length); err != nil {
		return err
	}
	for _, v := range a {
		if v < 0 || v > 1 {
			return &InvalidInputError{Name: name, Reason: "each entry must be in [0, 1]"}
		}
	}
	return nil
}

// PauliDiagonalDiamond returns sum |c|, in the coefficient units.
// InvalidInputError names n (1..4), then c (4^n finite entries).
func PauliDiagonalDiamond[T Float](n int, c []T) (T, error) {
	m, err := pauliCount(n)
	if err != nil {
		return 0, err
	}
	if err := checkReals("c", c, m); err != nil {
		return 0, err
	}
	s := T(0)
	for _, v := range c {
		s += abs(v)
	}
	return s, nil
}

// PauliChannelDiamond returns sum |p-q|, a dimensionless diamond distance.
// InvalidInputError names n (1..4), p, then q (4^n finite entries in [0,1]).
// Probability sums are not checked.
func PauliChannelDiamond[T Float](n int, p, q []T) (T, error) {
	m, err := pauliCount(n)
	if err != nil {
		return 0, err
	}
	return channelDistance(m, p, q)
}

func channelDistance[T Float](m int, p, q []T) (T, error) {
	if err := checkProbabilities("p", p, m); err != nil {
		return 0, err
	}
	if err := checkProbabilities("q", q, m); err != nil {
		return 0, err
	}
	s := T(0)
	for k := 0; k < m; k++ {
		s += abs(p[k] - q[k])
	}
	return s, nil
}

// QubitPtmDiamond returns (|x+y+z|+|x-y-z|+|y-x-z|+|z-x-y|)/4,
// where (x,y,z)=a-b; the diamond distance is dimensionless.
// InvalidInputError names a then b, each with three finite entries.
func QubitPtmDiamond[T Float](a, b []T) (T, error) {
	if err := checkReals("a", a, 3); err != nil {
		return 0, err
	}
	if err := checkReals("b", b, 3); err != nil {
		return 0, err
	}
	x, y, z := a[0]-b[0], a[1]-b[1], a[2]-b[2]
	s := abs((x + y) + z)
	s += abs((x - y) - z)
	s += abs((y - x) - z)
	s += abs((z - x) - y)
	return s * T(0.25), nil
}

// DepolarizingDiamond returns 2*|p-q|*(d^2-1)/d^2, a dimensionless distance.
// InvalidInputError names d, then nonfinite p or q; finite parameters are unrestricted.
func DepolarizingDiamond[T Float](d int, p, q T) (T, error) {
	if err := checkScalarDistance(d, p, q); err != nil {
		return 0, err
	}
	g := abs(p - q)
	f := T(d * d)
	return (g + g) * ((f - 1) / f), nil
}

// WeylChannelDiamond returns sum |p-q|, a dimensionless diamond distance.
// InvalidInputError names d, p, then q (d^2 finite entries in [0,1]); sums are unchecked.
func WeylChannelDiamond[T Float](d int, p, q []T) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	return channelDistance(d*d, p, q)
}

// DephasingDiamond returns 2*|p-q|*(d-1)/d, a dimensionless distance.
// InvalidInputError names d, then nonfinite p or q; finite parameters are unrestricted.
func DephasingDiamond[T Float](d int, p, q T) (T, error) {
	if err := checkScalarDistance(d, p, q); err != nil {
		return 0, err
	}
	g := abs(p - q)
	f := T(d)
	return (g + g) * ((f - 1) / f), nil
}

func checkScalarDistance[T Float](d int, p, q T) error {
	if err := checkDim("d", d); err != nil {
		return err
	}
	for i, v := range []T{p, q} {
		if !isFinite(v) {
			return &InvalidInputError{Name: []string{"p", "q"}[i], Reason: "each entry must be finite"}
		}
	}
	return nil
}

// WeylChannelChoi writes J=sum p[x*d+z]|X^x Z^z>><<X^x Z^z|, dimensionless,
// with input-first Choi indexing. Entries after d^4 are unchanged.
// InvalidInputError names d (1..4), p (d^2 finite entries in [0,1]), then out (room for d^4).
// Probability sums are not checked; output is untouched on validation errors.
func WeylChannelChoi[T Float](d int, p []T, out []Complex[T]) error {
	if d < 1 || d > 4 {
		return &InvalidInputError{Name: "d", Reason: "must be in 1..=4"}
	}
	if err := checkProbabilities("p", p, d*d); err != nil {
		return err
	}
	if err := checkRoom("out", len(out), d*d*d*d); err != nil {
		return err
	}
	for row := 0; row < d*d; row++ {
		i, a := row/d, row%d
		x := (a + d - i) % d
		for col := 0; col < d*d; col++ {
			j, b := col/d, col%d
			s := ComplexZero[T]()
			if x == (b+d-j)%d {
				for z := 0; z < d; z++ {
					tauZ := T(2*math.Pi) * T(z)
					angle := T(tauZ*(T(i)-T(j))) / T(d)
					phase := ComplexOne[T]()
					if z != 0 && i != j {
						phase = NewComplex(cos(angle), sin(angle))
					}
					s = s.Add(phase.Scale(p[x*d+z]))
				}
			}
			out[row*d*d+col] = s
		}
	}
	return nil
}
