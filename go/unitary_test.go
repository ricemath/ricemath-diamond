package diamond

import (
	"math"
	"testing"
)

func unitaryReplays[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "unitary_diamond_from_phases", func(_ string, _ []int, a []T) ([]T, error) {
		v, err := UnitaryDiamondFromPhases(a)
		return []T{v}, err
	})
	if r.rows != 26 || r.errorRows != 4 {
		t.Fatalf("phases: %+v", r)
	}
	r = replay(t, "unitary_diamond_qubit", func(_ string, _ []int, a []T) ([]T, error) {
		u, v := split(a, 8)
		d, err := UnitaryDiamondQubit(cm(u), cm(v))
		return []T{d}, err
	})
	if r.rows != 14 || r.errorRows != 3 {
		t.Fatalf("qubit: %+v", r)
	}
}

func TestUnitaryDiamondFromPhasesUnitaryDiamondQubitReplay(t *testing.T) {
	unitaryReplays[float64](t)
	unitaryReplays[float32](t)
}

func unitaryDiag[T Float](a, b T) []Complex[T] {
	return []Complex[T]{NewComplex(cos(a), sin(a)), ComplexZero[T](), ComplexZero[T](), NewComplex(cos(b), sin(b))}
}

func TestUnitaryDiamondFromPhasesOrderShiftRangeAndTwoForms(t *testing.T) {
	phases := []float64{0.25, 2.5, 1, 0.75}
	d := must(UnitaryDiamondFromPhases(phases))
	assertTwirlClose(t, must(UnitaryDiamondFromPhases([]float64{0.75, 1, 2.5, 0.25})), d, 4)
	for k := range phases {
		phases[k] += 3
	}
	assertTwirlClose(t, must(UnitaryDiamondFromPhases(phases)), d, 64)
	if d < 0 || d > 2 {
		t.Fatal(d)
	}
	id := unitaryDiag(0.0, 0.0)
	for _, pair := range [][2]float64{{0, 0.5}, {0.25, 2}, {-1, 1.5}, {0, 3}, {0, 0x1p-20}} {
		a, b := pair[0], pair[1]
		q := must(UnitaryDiamondQubit(id, unitaryDiag(a, b)))
		assertTwirlClose(t, q, must(UnitaryDiamondFromPhases([]float64{a, b})), 16)
		assertTwirlClose(t, must(UnitaryDiamondQubit(id, unitaryDiag(a+0.7, b+0.7))), q, 16)
	}
}

func TestUnitaryDiamondFromPhasesFloatAgreement(t *testing.T) {
	table := replayTable[float32]()
	count := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != "unitary_diamond_from_phases" || r[table.Col("error")] != "-" {
			continue
		}
		a, b := args[float32](r[table.Col("args")]), args[float64](r[table.Col("args")])
		big := 1.0
		for _, v := range b {
			big = math.Max(big, math.Abs(v))
		}
		x, y := must(UnitaryDiamondFromPhases(a)), must(UnitaryDiamondFromPhases(b))
		if math.Abs(float64(x)-y) > 64*eps[float32]()*big {
			t.Fatal(x, y)
		}
		count++
	}
	if count != 22 {
		t.Fatal(count)
	}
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
