package diamond

import "testing"

func TestMatrixAccess(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 2.0), NewComplex(3.0, 4.0)}
	if !closeValue(get(a, 1).Re, 3.0, 0) || !closeValue(get(a, 9).Re, 0.0, 0) {
		t.Fatal(a)
	}
	set(a, 0, ComplexReal(5.0))
	set(a, 9, ComplexReal(7.0))
	if !closeValue(get(a, 0).Re, 5.0, 0) {
		t.Fatal(a)
	}
	r := []float32{1, 2}
	setReal(r, 1, 3)
	setReal(r, 5, 3)
	if getReal(r, 1) <= 2.5 || getReal(r, 7) > 0 {
		t.Fatal(r)
	}
	p, err := prefixMut("w", r, 1)
	if err != nil || len(p) != 1 {
		t.Fatal(p, err)
	}
	p[0] = 9
	if !closeValue(r[0], float32(9), 0) {
		t.Fatal("prefix must share storage")
	}
	if _, err = prefixMut("w", r, 3); !errorMatches("InvalidInput:w", err) {
		t.Fatal(err)
	}
}

func TestMatrixHermitianView(t *testing.T) {
	a := []Complex[float64]{NewComplex(1.0, 9.0), NewComplex(99.0, 99.0), NewComplex(0.5, 0.25), NewComplex(2.0, 0.0)}
	for _, c := range []struct {
		i, j   int
		re, im float64
	}{{0, 0, 1, 0}, {1, 0, 0.5, 0.25}, {0, 1, 0.5, -0.25}} {
		got := hermAt(a, 2, c.i, c.j)
		if !closeValue(got.Re, c.re, 0) || !closeValue(got.Im, c.im, 0) {
			t.Fatal(c, got)
		}
	}
}
