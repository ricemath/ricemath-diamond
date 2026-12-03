package diamond

import (
	"math"
	"testing"
)

func pauliFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"pauli_diagonal_diamond": func(_ string, i []int, a []T) ([]T, error) { return scalarResult(PauliDiagonalDiamond(i[0], a)) },
		"pauli_channel_diamond": func(_ string, i []int, a []T) ([]T, error) {
			m := 1
			for k := 0; k < i[0]; k++ {
				m *= 4
			}
			p, q := split(a, m)
			return scalarResult(PauliChannelDiamond(i[0], p, q))
		},
		"qubit_ptm_diamond": func(_ string, _ []int, a []T) ([]T, error) {
			p, q := split(a, 3)
			return scalarResult(QubitPtmDiamond(p, q))
		},
		"depolarizing_diamond": func(_ string, i []int, a []T) ([]T, error) {
			return scalarResult(DepolarizingDiamond(i[0], a[0], a[1]))
		},
		"weyl_channel_diamond": func(_ string, i []int, a []T) ([]T, error) {
			p, q := split(a, i[0]*i[0])
			return scalarResult(WeylChannelDiamond(i[0], p, q))
		},
		"dephasing_diamond": func(_ string, i []int, a []T) ([]T, error) { return scalarResult(DephasingDiamond(i[0], a[0], a[1])) },
		"weyl_channel_choi": func(v string, i []int, a []T) ([]T, error) {
			d := i[0]
			n := d * d * d * d
			if v == "short" {
				n = 0
			}
			out := zeros[T](n)
			e := WeylChannelChoi(d, a, out)
			return flat(out), e
		},
	}
}

func replayPauli[T Float](t *testing.T) {
	replayNamed(t, replayTable[T](), pauliFunctions[T](), map[string][3]int{"pauli_diagonal_diamond": {10, 4, 6}, "pauli_channel_diamond": {10, 4, 6}, "qubit_ptm_diamond": {10, 2, 8}, "depolarizing_diamond": {12, 4, 8}})
	replayNamed(t, dataTable[T]("weyl"), pauliFunctions[T](), map[string][3]int{"weyl_channel_diamond": {10, 4, 6}, "dephasing_diamond": {10, 4, 6}, "weyl_channel_choi": {10, 4, 6}})
}

func TestPauliDiagonalDiamondPauliChannelDiamondQubitPtmDiamondDepolarizingDiamondDephasingDiamondWeylReplay(t *testing.T) {
	replayPauli[float64](t)
	replayPauli[float32](t)
}

func TestPauliF32AgreesWithF64(t *testing.T) {
	agreeFunctions(t, pauliFunctions[float32](), pauliFunctions[float64](), 28)
}

func pauliProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []int{1, 2, 4} {
		m := 1 << (2 * n)
		p, q, c := make([]T, m), make([]T, m), make([]T, m)
		for k := range p {
			p[k] = T(k) / T(m)
			q[k] = T(m-1-k) / T(m)
			c[k] = p[k] - q[k]
		}
		v := must(PauliChannelDiamond(n, p, q))
		if !closeValue(v, must(PauliChannelDiamond(n, q, p)), 0) || !closeValue(v, must(PauliDiagonalDiamond(n, c)), 0) || !closeValue(must(PauliChannelDiamond(n, p, p)), T(0), 0) {
			t.Fatal("Pauli symmetry and diagonal")
		}
	}
	for _, pq := range [][2]T{{0, 1}, {0.25, 0.75}, {0.1, 0.3}} {
		p, q := pq[0], pq[1]
		a, b := []T{1 - p, 1 - p, 1 - p}, []T{1 - q, 1 - q, 1 - q}
		if !closeValue(must(QubitPtmDiamond(a, b)), must(DepolarizingDiamond(2, p, q)), 16) {
			t.Fatal("PTM depolarizing")
		}
	}
	for _, n := range []int{-1, 0, 5, int(^uint(0) >> 1)} {
		_, a := PauliDiagonalDiamond[T](n, nil)
		_, b := PauliChannelDiamond[T](n, nil, nil)
		if !errorMatches("InvalidInput:n", a) || !errorMatches("InvalidInput:n", b) {
			t.Fatal("qubit count")
		}
	}
}

func TestPauliChannelDiamondRouteP(t *testing.T) {
	pauliProperties[float64](t)
	pauliProperties[float32](t)
}

func weylProperties[T Float](t *testing.T) {
	t.Helper()
	for _, d := range []int{1, 2, 3, 4, 16} {
		for _, dep := range []bool{false, true} {
			m := d
			if dep {
				m = d * d
			}
			weights := func(v T) []T {
				p := make([]T, d*d)
				for k := 0; k < m; k++ {
					p[k] = v / T(m)
				}
				p[0] = 1 - v + p[0]
				return p
			}
			a, b := T(0.125), T(0.875)
			p, q := weights(a), weights(b)
			exact := must(WeylChannelDiamond(d, p, q))
			scalar := must(DephasingDiamond(d, a, b))
			if dep {
				scalar = must(DepolarizingDiamond(d, a, b))
			}
			if !closeValue(exact, scalar, 128) {
				t.Fatal("Weyl scalar")
			}
			if d == 2 {
				reorder := func(a []T) []T { return []T{a[0], a[2], a[3], a[1]} }
				if !closeValue(exact, must(PauliChannelDiamond(1, reorder(p), reorder(q))), 8) {
					t.Fatal("Weyl Pauli")
				}
			}
			if d > 4 {
				continue
			}
			weylChoiProperties(t, d, p, q, exact)
		}
	}
}

func TestDephasingDiamondWeylChannelRouteP(t *testing.T) {
	weylProperties[float64](t)
	weylProperties[float32](t)
}

func weylChoiProperties[T Float](t *testing.T, d int, p, q []T, exact T) {
	t.Helper()
	j, k := zeros[T](d*d*d*d), zeros[T](d*d*d*d)
	if err := WeylChannelChoi(d, p, j); err != nil {
		t.Fatal(err)
	}
	if err := WeylChannelChoi(d, q, k); err != nil {
		t.Fatal(err)
	}
	bounds := must(DistanceBounds(d, d, j, k))
	if !closeValue(bounds.Lower, exact, 256) || !closeValue(bounds.Upper, exact, 256) {
		t.Fatal("Weyl bounds")
	}
	trace := zeros[T](d * d)
	if err := ChoiOutputTrace(d, d, j, trace); err != nil {
		t.Fatal(err)
	}
	for i, z := range trace {
		want := T(0)
		if i/d == i%d {
			want = 1
		}
		if !closeValue(z.Re, want, 32) || !closeValue(z.Im, T(0), 32) {
			t.Fatal("Weyl output trace")
		}
	}
}

func resultError[T any](_ T, err error) error { return err }
func TestPauliChannelDiamondErrorsNameFirstBadArgumentAndCheckRanges(t *testing.T) {
	good := []float64{0, 0, 0, 0}
	for _, bad := range []float64{math.NaN(), math.Inf(1), -0.1, 1.1} {
		p := []float64{bad, bad, bad, bad}
		for _, tc := range []struct {
			name string
			err  error
		}{
			{"p", resultError(PauliChannelDiamond(1, p, nil))}, {"q", resultError(PauliChannelDiamond(1, good, p))},
		} {
			if !errorMatches("InvalidInput:"+tc.name, tc.err) {
				t.Fatal(tc)
			}
		}
	}
	for _, tc := range []struct {
		name string
		err  error
	}{
		{"a", resultError(QubitPtmDiamond([]float64{math.NaN(), 0, 0}, nil))},
		{"b", resultError(QubitPtmDiamond(good[:3], []float64{math.Inf(1), 0, 0}))},
		{"d", resultError(DepolarizingDiamond(0, math.NaN(), math.NaN()))},
		{"p", resultError(DepolarizingDiamond(2, math.NaN(), math.NaN()))},
		{"q", resultError(DepolarizingDiamond(2, 0.0, math.NaN()))},
	} {
		if !errorMatches("InvalidInput:"+tc.name, tc.err) {
			t.Fatal(tc)
		}
	}
	if !closeValue(must(DepolarizingDiamond(1, -2.0, 3.0)), 0.0, 0) {
		t.Fatal("dimension one")
	}
}
