package diamond

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func TestDiamondBoundsTypes(t *testing.T) {
	b := DiamondBounds[float64]{Lower: 1, Upper: 2}
	var zero DiamondBounds[float32]
	if MaxDim != 16 || !(b.Lower < b.Upper) || math.Float32bits(zero.Upper) != 0 {
		t.Fatal("types")
	}
}

func TestDiamondBoundsFixtureReplay(t *testing.T) {
	replayBounds[float64](t, "values.tsv")
	replayBounds[float32](t, "values_f32.tsv")
}

func replayBounds[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range table.Rows {
		fn := row[table.Col("function")]
		if (fn != "diamond_bounds" && fn != "diamond_distance_bounds") || row[table.Col("error")] != "-" {
			continue
		}
		values, err := fixture.Floats(row[table.Col("o")], ";")
		if err != nil {
			t.Fatal(err)
		}
		b := DiamondBounds[T]{Lower: T(values[0]), Upper: T(values[1])}
		if b.Lower > b.Upper || math.Float64bits(float64(b.Lower)) != math.Float64bits(float64(T(values[0]))) || math.Float64bits(float64(b.Upper)) != math.Float64bits(float64(T(values[1]))) {
			t.Fatal("bound storage or ordering")
		}
		count++
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s: %d oracle bound pairs replayed (storage and ordering)", name, count)
}

func TestDiamondBoundsFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != float32(math.Ldexp(1, -23)) || epsilon[float64]() != math.Ldexp(1, -52) {
		t.Fatal("precision")
	}
	for _, pair := range [][2]float64{{abs(-2.0), 2}, {sqrt(4.0), 2}, {hypot(3.0, 4.0), 5}, {exp(0.0), 1}, {ln(1.0), 0}, {log2(8.0), 3}, {powf(2.0, 3.0), 8}, {sin(0.0), 0}, {cos(0.0), 1}, {floor(-1.5), -2}, {scalePow2(0.75, 4), 12}, {fromU32[float64](7), 7}, {fromUsize[float64](64), 64}, {toF64(float32(0.5)), 0.5}} {
		if math.Float64bits(pair[0]) != math.Float64bits(pair[1]) {
			t.Fatal(pair)
		}
	}
	if exponent(-6.0) != 3 || exponent(0.0) != 0 || !isNaN(fmin(1.0, math.NaN())) || fmax(math.NaN(), 2.0) != 2 || !math.Signbit(fmin(0.0, math.Copysign(0, -1))) {
		t.Fatal("exponents or comparison rules")
	}
	type named32 float32
	if !is32[named32]() || !math.IsInf(float64(fromUsize[float32](uint64(1)<<32)), 1) {
		t.Fatal("conversion")
	}
}

func TestDiamondBoundsChecks(t *testing.T) {
	c := NewComplex[float64]
	h := []Complex[float64]{c(1, 0), c(0.5, -0.25), c(0.5, 0.25), c(2, 0)}
	if checkHermitian("a", 2, h) != nil || checkUnitary("u", 1, []Complex[float64]{ComplexOne[float64]()}) != nil || checkDim("d", 16) != nil || checkRoom("out", 4, 4) != nil {
		t.Fatal("valid checks")
	}
	for _, tc := range []struct {
		err          error
		name, reason string
	}{
		{checkDim("d", 0), "d", "must be in 1 ..= MAX_DIM"},
		{checkDim("d", 17), "d", "must be in 1 ..= MAX_DIM"},
		{checkValues("a", []Complex[float64]{c(math.NaN(), 0)}, 2), "a", "has the wrong length"},
		{checkValues("a", []Complex[float64]{c(math.NaN(), 0)}, 1), "a", "each entry must be finite"},
		{checkHermitian("a", 1, []Complex[float64]{c(1, 1)}), "a", "must be Hermitian (the diagonal is not real)"},
		{checkHermitian("a", 2, []Complex[float64]{c(1, 0), c(1, 0), c(0, 0), c(1, 0)}), "a", "must be Hermitian"},
		{checkUnitary("u", 1, []Complex[float64]{c(2, 0)}), "u", "must be unitary"},
		{checkRoom("out", 3, 4), "out", "is too short"},
	} {
		var e *InvalidInputError
		if !errors.Is(tc.err, ErrInvalidInput) || !errors.As(tc.err, &e) || e.Name != tc.name || e.Reason != tc.reason {
			t.Fatalf("%v", tc.err)
		}
	}
}

func TestDiamondBoundsValidationBoundaries(t *testing.T) {
	checkBoundaries[float32](t)
	checkBoundaries[float64](t)
}

func checkBoundaries[T Float](t *testing.T) {
	t.Helper()
	h := []Complex[T]{NewComplex(T(1), T(64)*epsilon[T]())}
	if checkHermitian("a", 1, h) != nil {
		t.Fatal("Hermitian tolerance boundary")
	}
	h[0].Im *= 2
	if checkHermitian("a", 1, h) == nil {
		t.Fatal("Hermitian tolerance exceeded")
	}
	h[0] = ComplexReal(T(1) + fromF64[T](physicalTol/4))
	if checkUnitary("u", 1, h) != nil {
		t.Fatal("near unitary")
	}
	h[0] = ComplexReal(fromF64[T](math.MaxFloat64))
	if checkUnitary("u", 1, h) == nil {
		t.Fatal("overflow or nonfinite input")
	}
	if !isNaN(fmax(T(1), T(math.NaN()))) || fmin(T(math.NaN()), T(2)) != T(2) {
		t.Fatal("NaN ordering")
	}
}
