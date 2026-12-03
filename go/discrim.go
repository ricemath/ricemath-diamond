package diamond

import "math"

// UnitaryDiscriminationFromPhases returns min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2),
// a success probability, where q=1-w and s=sin(a/2) for the shortest phase arc
// a<pi, otherwise s=1. Phases are in radians. InvalidInputError checks prior
// in [0,1], then phases (1..MaxDim finite values), in signature order.
func UnitaryDiscriminationFromPhases[T Float](prior T, phases []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkDiscrimPhases(phases); err != nil {
		return 0, err
	}
	return discriminationSuccess(prior, halfArcSine(phases)), nil
}

// UnitaryDiscriminationQubit returns min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2),
// a probability, where q=1-w and s is half the eigenvalue gap of U†V.
// InvalidInputError checks prior in [0,1], then row-major 2x2 unitaries u and v
// for length, finite entries and unitarity within 2^-12, in that order.
func UnitaryDiscriminationQubit[T Float](prior T, u, v []Complex[T]) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkUnitary("u", 2, u); err != nil {
		return 0, err
	}
	if err := checkUnitary("v", 2, v); err != nil {
		return 0, err
	}
	return discriminationSuccess(prior, qubitHalfGap(u, v)), nil
}

func checkPrior[T Float](w T) error {
	if !isFinite(w) || w < 0 || w > 1 {
		return &InvalidInputError{Name: "prior", Reason: "must be finite and in [0, 1]"}
	}
	return nil
}

func checkDiscrimPhases[T Float](p []T) error {
	if len(p) == 0 || len(p) > MaxDim {
		return &InvalidInputError{Name: "phases", Reason: "must hold 1 ..= MAX_DIM phases"}
	}
	for _, v := range p {
		if !isFinite(v) {
			return &InvalidInputError{Name: "phases", Reason: "each phase must be finite"}
		}
	}
	return nil
}

func discriminationSuccess[T Float](w, s T) T {
	q := 1 - w
	g := w - q
	t := T(w*q) * T(s*s)
	return fmin(T(1), T(1+sqrt(T(g*g)+T(t*4)))*T(0.5))
}

// UnitaryDiamondCopiesFromPhases returns dimensionless 2*sin(N*a/2) when
// N*a<pi, else 2, for shortest phase arc a in radians and N=copies.
// InvalidInputError checks phases (1..MaxDim finite values), then positive copies.
func UnitaryDiamondCopiesFromPhases[T Float](phases []T, copies uint32) (T, error) {
	if err := checkDiscrimPhases(phases); err != nil {
		return 0, err
	}
	s, err := copiesSine(phases, copies)
	return 2 * s, err
}

// UnitaryDiscriminationCopiesFromPhases returns the probability
// min(1,(1+sqrt((w-q)^2+4*w*q*s^2))/2), q=1-w, s=sin(N*a/2) or 1
// when N*a>=pi. InvalidInputError checks prior in [0,1], finite phases in
// radians (1..MaxDim values), then positive copies, in that order.
func UnitaryDiscriminationCopiesFromPhases[T Float](prior T, phases []T, copies uint32) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkDiscrimPhases(phases); err != nil {
		return 0, err
	}
	s, err := copiesSine(phases, copies)
	if err != nil {
		return 0, err
	}
	return discriminationSuccess(prior, s), nil
}

// CopiesForPerfectDiscrimination returns the smallest positive count N with
// T(N)*a>=pi for shortest phase arc a in radians. InvalidInputError names
// phases for length outside 1..MaxDim or nonfinite values. NoValueError means
// a zero arc or no perfect discrimination within uint32 copies.
func CopiesForPerfectDiscrimination[T Float](phases []T) (uint32, error) {
	if err := checkDiscrimPhases(phases); err != nil {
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
	if len(a) != n {
		return &InvalidInputError{Name: name, Reason: "has the wrong length"}
	}
	for _, v := range a {
		if !isFinite(v) || v < 0 || v > 1 {
			return &InvalidInputError{Name: name, Reason: "each entry must be finite and in [0, 1]"}
		}
	}
	return nil
}
func discriminationFinish[T Float](s T) T { return fmin(T(1), (1+s)*T(0.5)) }

// PauliChannelDiscrimination returns min(1,(1+sum |w*p-(1-w)*q|)/2),
// a probability. InvalidInputError checks prior in [0,1], n in 1..4, then
// p and q for 4^n finite entries in [0,1]. Probability sums are unchecked.
func PauliChannelDiscrimination[T Float](prior T, n int, p, q []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	m, err := pauliCount(n)
	if err != nil {
		return 0, err
	}
	if err := checkUnitValues("p", p, m); err != nil {
		return 0, err
	}
	if err := checkUnitValues("q", q, m); err != nil {
		return 0, err
	}
	v := 1 - prior
	s := T(0)
	for k := 0; k < m; k++ {
		s += abs(T(prior*p[k]) - T(v*q[k]))
	}
	return discriminationFinish(s), nil
}

// DepolarizingDiscrimination returns min(1,(1+|c0|+(d*d-1)*|c1|)/2), a
// probability, where c0=w*(1-p+p/d²)-(1-w)*(1-q+q/d²) and
// c1=(w*p-(1-w)*q)/d². InvalidInputError checks prior in [0,1], d in
// 1..MaxDim, then finite p and q in [0,1], in that order.
func DepolarizingDiscrimination[T Float](prior T, d int, p, q T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkUnitValues("p", []T{p}, 1); err != nil {
		return 0, err
	}
	if err := checkUnitValues("q", []T{q}, 1); err != nil {
		return 0, err
	}
	v := 1 - prior
	f := T(d * d)
	c0 := T(prior*(1-p+p/f)) - T(v*(1-q+q/f))
	c1 := (T(prior*p) - T(v*q)) / f
	return discriminationFinish(abs(c0) + T((f-1)*abs(c1))), nil
}

// QubitPtmDiscrimination returns min(1,(1+sum |w*p(a)-(1-w)*p(b)|)/2),
// a probability, with p(x,y,z)=(1+x+y+z,1+x-y-z,1-x+y-z,1-x-y+z)/4.
// InvalidInputError checks prior in [0,1], then a and b for three finite
// dimensionless X,Y,Z diagonal values; positivity is unchecked.
func QubitPtmDiscrimination[T Float](prior T, a, b []T) (T, error) {
	if err := checkPrior(prior); err != nil {
		return 0, err
	}
	if err := checkDiscrimFinite3("a", a); err != nil {
		return 0, err
	}
	if err := checkDiscrimFinite3("b", b); err != nil {
		return 0, err
	}
	pa, pb := discrimProbs(a), discrimProbs(b)
	v := 1 - prior
	s := T(0)
	for k, x := range pa {
		s += abs(T(prior*x) - T(v*pb[k]))
	}
	return discriminationFinish(s), nil
}

func checkDiscrimFinite3[T Float](name string, a []T) error {
	if len(a) != 3 {
		return &InvalidInputError{Name: name, Reason: "must have three finite values"}
	}
	for _, v := range a {
		if !isFinite(v) {
			return &InvalidInputError{Name: name, Reason: "must have three finite values"}
		}
	}
	return nil
}

func discrimProbs[T Float](a []T) [4]T {
	x, y, z := a[0], a[1], a[2]
	return [4]T{((1 + x) + y + z) * T(0.25), ((1 + x) - y - z) * T(0.25), ((1 - x) + y - z) * T(0.25), ((1 - x) - y + z) * T(0.25)}
}
