package diamond

import "math"

// UnitaryDiamondFromPhases returns dimensionless 2 sin(a/2) for shortest enclosing arc a < pi, else 2.
// Phases are eigenphases of U^dagger V in radians. The result lies in [0,2], without a factor of one half.
// InvalidInputError names phases for a length outside 1..MaxDim or any nonfinite entry, in that order.
func UnitaryDiamondFromPhases[T Float](phases []T) (T, error) {
	if len(phases) == 0 || len(phases) > MaxDim {
		return 0, &InvalidInputError{Name: "phases", Reason: "must hold 1 ..= MAX_DIM phases"}
	}
	for _, p := range phases {
		if !isFinite(p) {
			return 0, &InvalidInputError{Name: "phases", Reason: "each phase must be finite"}
		}
	}
	return 2 * halfArcSine(phases), nil
}

// UnitaryDiamondQubit returns dimensionless min(2,sqrt(|(w00-w11)^2+4 w01 w10|)), W = U^dagger V.
// The row-major 2x2 gate matrices are dimensionless; the result is the diamond norm in [0,2].
// InvalidInputError checks u then v for four finite entries and unitarity within 2^-12 per entry.
func UnitaryDiamondQubit[T Float](u, v []Complex[T]) (T, error) {
	if err := checkUnitary("u", 2, u); err != nil {
		return 0, err
	}
	if err := checkUnitary("v", 2, v); err != nil {
		return 0, err
	}
	return 2 * qubitHalfGap(u, v), nil
}

func halfArcSine[T Float](phases []T) T {
	tau := T(2 * math.Pi)
	n := min(len(phases), MaxDim)
	var x [MaxDim]T
	for k, theta := range phases[:n] {
		r := theta - T(tau*floor(theta/tau))
		if r >= tau || r < 0 {
			r = 0
		}
		j := k
		for j > 0 && x[j-1] > r {
			x[j] = x[j-1]
			j--
		}
		x[j] = r
	}
	first, last := x[0], x[n-1]
	best, at := (first+tau)-last, n-1
	for k := 0; k < n-1; k++ {
		g := x[k+1] - x[k]
		if g > best {
			best, at = g, k
		}
	}
	a := last - first
	if at != n-1 {
		a = (x[at] + tau) - x[at+1]
	}
	if a >= T(math.Pi) {
		return 1
	}
	return sin(a * T(0.5))
}

func qubitHalfGap[T Float](u, v []Complex[T]) T {
	w := func(i, j int) Complex[T] { return u[i].Conj().Mul(v[j]).Add(u[2+i].Conj().Mul(v[2+j])) }
	e := w(0, 0).Sub(w(1, 1))
	p := w(0, 1).Mul(w(1, 0))
	z := e.Mul(e).Add(p.Scale(4))
	s := sqrt(hypot(z.Re, z.Im)) * T(0.5)
	return fmin(s, T(1))
}
