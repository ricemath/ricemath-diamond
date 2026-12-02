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
