package diamond

import (
	"math"
	"slices"
)

// UnitaryDiscriminationFromPhases returns probability min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2), q=1-w.
// Here s=sin(a/2) for shortest arc a<pi, else 1; phases are radians.
// InvalidInputError checks prior in [0,1], then 1..MaxDim finite phases.
func UnitaryDiscriminationFromPhases[T Float](prior T, phases []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	d, err := UnitaryDiamondFromPhases(phases)
	return discriminationSuccess(prior, d*T(0.5)), err
}

// UnitaryDiscriminationQubit returns probability min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2), q=1-w.
// Here s is half the eigenvalue gap of U†V. InvalidInputError checks prior in [0,1],
// then u and v for four finite entries and unitarity within 2^-12.
func UnitaryDiscriminationQubit[T Float](prior T, u, v []Complex[T]) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	d, err := UnitaryDiamondQubit(u, v)
	return discriminationSuccess(prior, d*T(0.5)), err
}

func checkPrior[T Float](w T) error {
	if !isFinite(w) || w < 0 || w > 1 {
		return &InvalidInputError{Name: "prior", Reason: "must be finite and in [0, 1]"}
	}
	return nil
}

func discriminationSuccess[T Float](w, s T) T {
	q := 1 - w
	g := w - q
	t := T(w*q) * T(s*s)
	return fmin(T(1), T(1+sqrt(T(g*g)+T(t*4)))*T(0.5))
}

// UnitaryDiamondCopiesFromPhases returns dimensionless 2*sin(N*a/2) for N*a<pi, else 2 (a in radians).
// InvalidInputError checks 1..MaxDim finite phases, then positive copies.
func UnitaryDiamondCopiesFromPhases[T Float](phases []T, copies uint32) (T, error) {
	if _, err := UnitaryDiamondFromPhases(phases); err != nil {
		return 0, err
	}
	s, err := copiesSine(phases, copies)
	return 2 * s, err
}

// UnitaryDiscriminationCopiesFromPhases returns probability min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2),
// q=1-w, s=sin(N*a/2) or 1 when N*a>=pi. InvalidInputError checks prior in [0,1],
// then 1..MaxDim finite phases in radians, then positive copies.
func UnitaryDiscriminationCopiesFromPhases[T Float](prior T, phases []T, copies uint32) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	d, err := UnitaryDiamondCopiesFromPhases(phases, copies)
	return discriminationSuccess(prior, d*T(0.5)), err
}

// CopiesForPerfectDiscrimination returns the smallest positive count N with T(N)*a>=pi (a in radians).
// InvalidInputError checks 1..MaxDim finite phases; NoValueError means zero arc or a count exceeding uint32.
func CopiesForPerfectDiscrimination[T Float](phases []T) (uint32, error) {
	if _, err := UnitaryDiamondFromPhases(phases); err != nil {
		return 0, err
	}
	a := copiesArc(phases)
	pi := T(math.Pi)
	if a <= 0 || T(math.MaxUint32)*a < pi {
		return 0, &NoValueError{Reason: "no perfect discrimination within u32 copies"}
	}
	lo, hi := uint32(1), uint32(math.MaxUint32)
	for lo < hi {
		mid := lo + (hi-lo)/2
		if T(mid)*a >= pi {
			hi = mid
		} else {
			lo = mid + 1
		}
	}
	return lo, nil
}

func copiesSine[T Float](phases []T, copies uint32) (T, error) {
	if copies == 0 {
		return 0, &InvalidInputError{Name: "copies", Reason: "must be positive"}
	}
	b := T(copies) * copiesArc(phases)
	if b >= T(math.Pi) {
		return 1, nil
	}
	return sin(b * T(0.5)), nil
}

func copiesArc[T Float](phases []T) T {
	tau := T(2 * math.Pi)
	n := len(phases)
	var x [MaxDim]T
	for k, theta := range phases {
		r := theta - T(tau*floor(theta/tau))
		if r >= tau || r < 0 {
			r = 0
		}
		x[k] = r
	}
	slices.Sort(x[:n])
	first, last := x[0], x[n-1]
	best, at := (first+tau)-last, n-1
	for k := 0; k < n-1; k++ {
		gap := x[k+1] - x[k]
		if gap > best {
			best, at = gap, k
		}
	}
	if at == n-1 {
		return last - first
	}
	return (x[at] + tau) - x[at+1]
}

func checkUnitValues[T Float](name string, a []T, n int) error {
	if err := checkProbabilities(name, a, n); err != nil {
		if len(a) != n {
			return err
		}
		return &InvalidInputError{Name: name, Reason: "each entry must be finite and in [0, 1]"}
	}
	return nil
}
func discriminationFinish[T Float](s T) T { return fmin(T(1), (1+s)*T(0.5)) }

// PauliChannelDiscrimination returns probability min(1,(1+sum |w*p-(1-w)*q|)/2).
// InvalidInputError checks prior in [0,1], n in 1..4, then p and q (4^n finite entries in [0,1]); sums are unchecked.
func PauliChannelDiscrimination[T Float](prior T, n int, p, q []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	m, err := pauliCount(n)
	if err != nil {
		return 0, err
	}
	for k, values := range [][]T{p, q} {
		if err := checkUnitValues([]string{"p", "q"}[k], values, m); err != nil {
			return 0, err
		}
	}
	v := 1 - prior
	s := T(0)
	for k := 0; k < m; k++ {
		s += abs(T(prior*p[k]) - T(v*q[k]))
	}
	return discriminationFinish(s), nil
}

// DepolarizingDiscrimination returns probability min(1,(1+|c0|+(d*d-1)*|c1|)/2),
// c0=w*(1-p+p/d²)-(1-w)*(1-q+q/d²), c1=(w*p-(1-w)*q)/d².
// InvalidInputError checks prior in [0,1], d in 1..MaxDim, then finite p and q in [0,1].
func DepolarizingDiscrimination[T Float](prior T, d int, p, q T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	for k, value := range []T{p, q} {
		if err := checkUnitValues([]string{"p", "q"}[k], []T{value}, 1); err != nil {
			return 0, err
		}
	}
	v := 1 - prior
	f := T(d * d)
	c0 := T(prior*(1-p+p/f)) - T(v*(1-q+q/f))
	c1 := (T(prior*p) - T(v*q)) / f
	return discriminationFinish(abs(c0) + T((f-1)*abs(c1))), nil
}

// QubitPtmDiscrimination returns probability min(1,(1+sum |w*p(a)-(1-w)*p(b)|)/2),
// p(x,y,z)=(1+x+y+z,1+x-y-z,1-x+y-z,1-x-y+z)/4, dimensionless.
// InvalidInputError checks prior in [0,1], then a and b (three finite values); positivity is unchecked.
func QubitPtmDiscrimination[T Float](prior T, a, b []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	for k, values := range [][]T{a, b} {
		if err := checkReals([]string{"a", "b"}[k], values, 3); err != nil {
			return 0, err
		}
	}
	pa, pb := discrimProbs(a), discrimProbs(b)
	v := 1 - prior
	s := T(0)
	for k, x := range pa {
		s += abs(T(prior*x) - T(v*pb[k]))
	}
	return discriminationFinish(s), nil
}

func discrimProbs[T Float](a []T) [4]T {
	x, y, z := a[0], a[1], a[2]
	return [4]T{((1 + x) + y + z) * T(0.25), ((1 + x) - y - z) * T(0.25), ((1 - x) + y - z) * T(0.25), ((1 - x) - y + z) * T(0.25)}
}
