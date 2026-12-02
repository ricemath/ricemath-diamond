package diamond

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func TestComplexArithmetic(t *testing.T) {
	p, q := NewComplex(1.0, 2.0), NewComplex(3.0, -1.0)
	for _, tc := range []struct{ got, want Complex[float64] }{
		{p.Add(q), NewComplex(4.0, 1.0)},
		{p.Sub(q), NewComplex(-2.0, 3.0)},
		{p.Mul(q), NewComplex(5.0, 5.0)},
		{p.Neg(), NewComplex(-1.0, -2.0)},
		{p.Conj(), NewComplex(1.0, -2.0)},
		{p.Scale(0.5), NewComplex(0.5, 1.0)},
		{ComplexZero[float64]().Add(ComplexOne[float64]()), ComplexReal(1.0)},
		{ComplexReal(2.5), NewComplex(2.5, 0.0)},
	} {
		if math.Float64bits(tc.got.Re) != math.Float64bits(tc.want.Re) || math.Float64bits(tc.got.Im) != math.Float64bits(tc.want.Im) {
			t.Fatalf("got %v want %v", tc.got, tc.want)
		}
	}
}

func TestComplexModulusAndFlags(t *testing.T) {
	z := NewComplex(float32(3), float32(4))
	if math.Float32bits(z.Abs()) != math.Float32bits(5) || math.Float32bits(z.NormSqr()) != math.Float32bits(25) {
		t.Fatal(z)
	}
	if !isFinite(NewComplex(float32(3e30), float32(4e30)).Abs()) {
		t.Fatal("large modulus")
	}
	var zero Complex[float64]
	if !z.IsFinite() || NewComplex(1.0, math.NaN()).IsFinite() || zero != ComplexZero[float64]() {
		t.Fatal("flags or zero")
	}
}

func TestComplexFixtureReplay(t *testing.T) {
	replayComplex[float64](t, "values.tsv")
	replayComplex[float32](t, "values_f32.tsv")
}

func replayComplex[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range table.Rows {
		args, err := fixture.Floats(row[table.Col("args")], ";")
		if err != nil {
			t.Fatal(err)
		}
		for i := 0; i+1 < len(args); i += 2 {
			x, y := T(args[i]), T(args[i+1])
			z := NewComplex(x, y)
			if !z.IsFinite() {
				continue
			}
			if math.Float64bits(float64(z.Conj().Im)) != math.Float64bits(float64(-y)) || math.Float64bits(float64(z.Re)) != math.Float64bits(float64(x)) {
				t.Fatal("parts or conjugate")
			}
			want := math.Hypot(float64(x), float64(y))
			if math.Abs(float64(z.Abs())-want) > 4*float64(epsilon[T]())*math.Max(1, want) {
				t.Fatal("modulus")
			}
			count++
		}
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s: %d complex input pairs replayed (representation and modulus)", name, count)
}

func TestComplexProductRounding(t *testing.T) {
	x, y := float32(1+0x1p-23), float32(1-0x1p-23)
	z := NewComplex(x, float32(1)).Mul(NewComplex(y, float32(1)))
	if math.Float32bits(z.Re) != 0 {
		t.Fatal("product must round before subtraction", z)
	}
	a, b := 1+0x1p-27, 1-0x1p-27
	if math.Float64bits(NewComplex(a, 1.0).Mul(NewComplex(b, 1.0)).Re) != 0 {
		t.Fatal("f64 product rounding")
	}
}
