package diamond

import (
	"math"
	"testing"
)

// Rust coverage map: diamond_bounds -> NewDiamondBounds; diamond_distance_bounds -> DistanceBounds.
func evaluateBounds[T Float](name string, i []int, a []T) (Bounds[T], error) {
	if name == "diamond_bounds" {
		return NewDiamondBounds(i[0], i[1], cm(a))
	}
	n := i[0] * i[1]
	j1, j2 := split(a, 2*n*n)
	return DistanceBounds(i[0], i[1], cm(j1), cm(j2))
}

func boundsFunction[T Float](name string) replayFunc[T] {
	return func(_ string, i []int, a []T) ([]T, error) {
		b, err := evaluateBounds(name, i, a)
		return []T{b.Lower, b.Upper}, err
	}
}

func replayChannelBounds[T Float](t *testing.T) {
	t.Helper()
	for name, want := range map[string][2]int{"diamond_bounds": {19, 4}, "diamond_distance_bounds": {16, 5}} {
		r := replay(t, name, boundsFunction[T](name))
		if [2]int{r.rows, r.errorRows} != want {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}
func TestNewDiamondBoundsDistanceBoundsReplayF64(t *testing.T) { replayChannelBounds[float64](t) }
func TestNewDiamondBoundsDistanceBoundsReplayF32(t *testing.T) { replayChannelBounds[float32](t) }

// Route P: ordered bounds, exact Pauli and scalar-input cases, and f32 agreement.
func orderedBounds[T Float](t *testing.T) {
	t.Helper()
	table := replayTable[T]()
	count, exact := 0, 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		if (name != "diamond_bounds" && name != "diamond_distance_bounds") || r[table.Col("error")] != "-" {
			continue
		}
		dims, field := ints(r[table.Col("ints")]), r[table.Col("args")]
		b, err := evaluateBounds(name, dims, args[T](field))
		if err != nil {
			t.Fatal(err)
		}
		if b.Lower > b.Upper {
			t.Fatal("unordered")
		}
		count++
		scale := num(r[table.Col("scale")])
		if r[table.Col("case")] == "pauli" || dims[0] == 1 {
			if !within(float64(b.Upper-b.Lower), num(r[table.Col("k")])*eps[T]()*scale) {
				t.Fatal("not exact")
			}
			exact++
		}
		c, err := evaluateBounds(name, dims, args[float64](field))
		if err != nil {
			t.Fatal(err)
		}
		bound := 128 * eps[T]() * scale
		if math.Abs(float64(b.Lower)-c.Lower) > bound || math.Abs(float64(b.Upper)-c.Upper) > bound {
			t.Fatal("precision agreement")
		}
	}
	if count != 26 || exact < 3 {
		t.Fatalf("counts %d %d", count, exact)
	}
}

func TestNewDiamondBoundsDistanceBoundsOrderedExactAndF32(t *testing.T) {
	orderedBounds[float64](t)
	orderedBounds[float32](t)
}

func TestDistanceBoundsDifferenceAgreesByBits(t *testing.T) {
	table := replayTable[float64]()
	count := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != "diamond_distance_bounds" || r[table.Col("error")] != "-" || count == 3 {
			continue
		}
		i := ints(r[table.Col("ints")])
		n := i[0] * i[1]
		a, b := split(args[float64](r[table.Col("args")]), 2*n*n)
		j1, j2 := cm(a), cm(b)
		diff := zeros[float64](n * n)
		for k := range diff {
			diff[k] = j1[k].Sub(j2[k])
		}
		x, err := DistanceBounds(i[0], i[1], j1, j2)
		if err != nil {
			t.Fatal(err)
		}
		y, err := NewDiamondBounds(i[0], i[1], diff)
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(x.Lower) != math.Float64bits(y.Lower) || math.Float64bits(x.Upper) != math.Float64bits(y.Upper) {
			t.Fatal("difference bits")
		}
		count++
	}
	if count != 3 {
		t.Fatal(count)
	}
}

func TestNewDiamondBoundsDistanceBoundsDimensionAndArgumentOrder(t *testing.T) {
	bad := []Complex[float64]{{Re: math.NaN()}}
	good := []Complex[float64]{{Re: 1}}
	for _, tc := range []struct {
		in, out int
		j1, j2  []Complex[float64]
		want    string
	}{
		{0, 0, bad, nil, "d_in"},
		{17, 0, bad, nil, "d_in"},
		{1, 0, bad, nil, "d_out"},
		{4, 8, bad, nil, "d_out"},
		{1, 1, bad, nil, "j1"},
		{1, 1, good, bad, "j2"},
	} {
		_, err := DistanceBounds(tc.in, tc.out, tc.j1, tc.j2)
		requireInput(t, err, tc.want)
		_, err = NewDiamondBounds(tc.in, tc.out, tc.j1)
		want := tc.want
		if want == "j1" {
			want = "j"
		}
		if tc.want != "j2" {
			requireInput(t, err, want)
		}
	}
}
