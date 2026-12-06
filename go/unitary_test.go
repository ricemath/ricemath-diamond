package diamond

import (
	"math"
	"testing"
)

func unitaryDiag[T Float](a, b T) []Complex[T] {
	return []Complex[T]{NewComplex(cos(a), sin(a)), ComplexZero[T](), ComplexZero[T](), NewComplex(cos(b), sin(b))}
}

func TestUnitaryDiamondFromPhasesArcs(t *testing.T) {
	for _, c := range []struct {
		phases []float64
		want   float64
	}{
		{[]float64{1}, 0},
		{[]float64{0.5, 0.5}, 0},
		{[]float64{0, 2.1, 4.2}, 1},
		{[]float64{0.1, -0.1}, math.Sin(0.1)},
	} {
		assertTwirlClose(t, halfArcSine(c.phases), c.want, 4)
	}
	a := halfArcSine([]float32{3, 0.5, 1})
	b := halfArcSine([]float32{1, 3, 0.5})
	if math.Float32bits(a) != math.Float32bits(b) {
		t.Fatal(a, b)
	}
}

func TestUnitaryDiamondQubitGap(t *testing.T) {
	id := unitaryDiag(0.0, 0.0)
	h := math.Sqrt(0.5)
	had := []Complex[float64]{ComplexReal(h), ComplexReal(h), ComplexReal(h), ComplexReal(-h)}
	assertTwirlClose(t, qubitHalfGap(id, id), 0, 0)
	assertTwirlClose(t, qubitHalfGap(id, had), 1, 4)
	assertTwirlClose(t, must(UnitaryDiamondQubit(had, had)), 0, 4)
}

func unitaryInputChecks[T Float](t *testing.T) {
	t.Helper()
	for _, p := range [][]T{nil, make([]T, 17), {T(math.Inf(1))}, {T(math.NaN())}} {
		_, err := UnitaryDiamondFromPhases(p)
		assertTwirlError(t, err, "phases")
	}
	id := unitaryDiag(T(0), T(0))
	bad := append([]Complex[T](nil), id...)
	bad[0].Re = T(math.NaN())
	_, err := UnitaryDiamondQubit(bad, id[:2])
	assertTwirlError(t, err, "u")
	_, err = UnitaryDiamondQubit(id[:3], id)
	assertTwirlError(t, err, "u")
	bad[0] = ComplexReal(T(2))
	_, err = UnitaryDiamondQubit(id, bad)
	assertTwirlError(t, err, "v")
	_, err = UnitaryDiamondQubit(id, id[:3])
	assertTwirlError(t, err, "v")
}

func TestUnitaryDiamondFromPhasesUnitaryDiamondQubitInputChecks(t *testing.T) {
	unitaryInputChecks[float64](t)
	unitaryInputChecks[float32](t)
}
