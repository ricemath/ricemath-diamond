package diamond

import "testing"

func TestChoiFromKraus(t *testing.T) {
	out := make([]Complex[float64], 1)
	if err := ChoiFromKraus(1, 1, []Complex[float64]{ComplexOne[float64]()}, out); err != nil {
		t.Fatal(err)
	}
	if out[0].Re != 1 { t.Fatal(out) }
}
