package diamond

import "testing"

func TestMatrixAccess(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 2.0), NewComplex(3.0, 4.0)}
	set(a, 0, ComplexReal(5.0))
	set(a, 9, ComplexReal(7.0))
	r := []float32{1, 2}
	setReal(r, 1, 3)
	setReal(r, 5, 3)
	p, err := prefixMut("w", r, 1)
	for _, ok := range []bool{
		closeValue(get(a, 1).Re, 3.0, 0), closeValue(get(a, 9).Re, 0.0, 0),
		closeValue(get(a, 0).Re, 5.0, 0), getReal(r, 1) > 2.5, getReal(r, 7) <= 0,
		err == nil && len(p) == 1,
	} {
		if !ok {
			t.Fatal(a, r, p, err)
		}
	}
	if _, err = prefixMut("w", r, 3); !errorMatches("InvalidInput:w", err) {
		t.Fatal(err)
	}
}

func TestMatrixHermitianView(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 9.0), NewComplex(99.0, 99.0), NewComplex(0.5, 0.25), NewComplex(2.0, 0.0)}
	for n, want := range []Complex[float64]{{Re: 1}, {Re: 0.5, Im: -0.25}, {Re: 0.5, Im: 0.25}, {Re: 2}} {
		got := hermAt(a, 2, n/2, n%2)
		if !closeValue(got.Re, want.Re, 0) || !closeValue(got.Im, want.Im, 0) {
			t.Fatal(n, got)
		}
	}
}
