package diamond

import (
	"math"
	"strings"
	"testing"
)

func choiFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"choi_from_kraus":   replayMap(ChoiFromKraus[T], func(i []int) int { n := i[0] * i[1]; return n * n }),
		"choi_of_unitary":   replayMatrix(ChoiOfUnitary[T], func(i []int) int { d := i[0]; return d * d * d * d }),
		"choi_output_trace": replayMap(ChoiOutputTrace[T], func(i []int) int { return i[0] * i[0] }),
	}
}

func replayChoi[T Float](t *testing.T) {
	t.Helper()
	counts := map[string][2]int{"choi_from_kraus": {15, 6}, "choi_of_unitary": {7, 2}, "choi_output_trace": {13, 3}}
	for name, f := range choiFunctions[T]() {
		r := replay(t, name, f)
		if [2]int{r.rows, r.errorRows} != counts[name] {
			t.Errorf("%s: %+v", name, r)
		}
	}
}

func TestReplayF64(t *testing.T) { replayChoi[float64](t) }
func TestReplayF32(t *testing.T) { replayChoi[float32](t) }

func TestReplayRejectsChangedChoiFromKraus(t *testing.T) {
	f := choiFunctions[float64]()["choi_from_kraus"]
	changed := func(v string, i []int, a []float64) ([]float64, error) {
		y, err := f(v, i, a)
		for k := range y {
			y[k] *= 1 + 1e-6
		}
		return y, err
	}
	r, failures := replayRows(replayTable[float64](t), "choi_from_kraus", changed)
	if r.rows != 15 || len(failures) == 0 || !strings.HasPrefix(failureMessage(failures), "failed rows") {
		t.Fatalf("mutation escaped: %+v %v", r, failures)
	}
	t.Logf("changed ChoiFromKraus rejected: %s", failureMessage(failures))
}

func pauliKraus[T Float]() []Complex[T] {
	si, sy := sqrt(T(0.5)), sqrt(T(0.125))
	z := ComplexZero[T]()
	return []Complex[T]{
		ComplexReal(si), z, z, ComplexReal(si), z, ComplexReal(T(0.5)), ComplexReal(T(0.5)), z,
		z, NewComplex(0, -sy), NewComplex(0, sy), z, ComplexReal(sy), z, z, ComplexReal(-sy),
	}
}

func pauliTrace[T Float](t *testing.T) {
	t.Helper()
	j, tr := zeros[T](16), zeros[T](4)
	if err := ChoiFromKraus(2, 2, pauliKraus[T](), j); err != nil {
		t.Fatal(err)
	}
	if err := ChoiOutputTrace(2, 2, j, tr); err != nil {
		t.Fatal(err)
	}
	for i, want := range []T{1, 0, 0, 1} {
		if !closeValue(tr[i].Re, want, 8) || !closeValue(tr[i].Im, T(0), 8) {
			t.Fatal(tr)
		}
	}
}

func TestChoiOutputTracePauliChannelIsIdentity(t *testing.T) {
	pauliTrace[float64](t)
	pauliTrace[float32](t)
}

func unitaryGates[T Float](t *testing.T) {
	t.Helper()
	z, o, s := ComplexZero[T](), ComplexOne[T](), sqrt(T(0.5))
	for _, u := range [][]Complex[T]{
		{o},
		{o, z, z, o},
		{z, o, o, z},
		{z, NewComplex(T(0), T(-1)), NewComplex(T(0), T(1)), z},
		{o, z, z, ComplexReal(T(-1))},
		{ComplexReal(s), ComplexReal(s), ComplexReal(s), ComplexReal(-s)},
	} {
		d := 2
		if len(u) == 1 {
			d = 1
		}
		a, b := zeros[T](d*d*d*d), zeros[T](d*d*d*d)
		if err := ChoiFromKraus(d, d, u, a); err != nil {
			t.Fatal(err)
		}
		if err := ChoiOfUnitary(d, u, b); err != nil {
			t.Fatal(err)
		}
		for i := range a {
			if math.Float64bits(float64(a[i].Re)) != math.Float64bits(float64(b[i].Re)) || math.Float64bits(float64(a[i].Im)) != math.Float64bits(float64(b[i].Im)) {
				t.Fatalf("entry %d: %v %v", i, a[i], b[i])
			}
		}
	}
}

func TestChoiOfUnitaryKrausMatchesByBits(t *testing.T) {
	unitaryGates[float64](t)
	unitaryGates[float32](t)
}

func TestChoiShortOutputNamesOut(t *testing.T) {
	u := []Complex[float64]{ComplexOne[float64]()}
	for name := range choiFunctions[float64]() {
		var err error
		switch name {
		case "choi_from_kraus":
			err = ChoiFromKraus(1, 1, u, nil)
		case "choi_of_unitary":
			err = ChoiOfUnitary(1, u, nil)
		case "choi_output_trace":
			err = ChoiOutputTrace(1, 1, u, nil)
		}
		if !errorMatches("InvalidInput:out", err) {
			t.Fatalf("%s: %v", name, err)
		}
	}
	id := []Complex[float64]{ComplexOne[float64](), {}, {}, ComplexOne[float64]()}
	if !errorMatches("InvalidInput:out", ChoiOfUnitary(2, id, zeros[float64](1))) {
		t.Fatal("short unitary output")
	}
}

