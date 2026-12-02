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

// Route P: the Pauli channel's partial trace is I within 8 eps.
func pauliTraceIsIdentity[T Float](t *testing.T) {
	t.Helper()
	si, syz := sqrt(T(0.5)), sqrt(T(0.125))
	kraus := []Complex[T]{
		{Re: si},
		{},
		{},
		{Re: si},
		{},
		{Re: 0.5},
		{Re: 0.5},
		{},
		{},
		{Im: -syz},
		{Im: syz},
		{},
		{Re: syz},
		{},
		{},
		{Re: -syz},
	}
	j, trace := zeros[T](16), zeros[T](4)
	if err := ChoiFromKraus(2, 2, kraus, j); err != nil {
		t.Fatal(err)
	}
	if err := ChoiOutputTrace(2, 2, j, trace); err != nil {
		t.Fatal(err)
	}
	for i, want := range []T{1, 0, 0, 1} {
		if !closeValue(trace[i].Re, want, 8) || !closeValue(trace[i].Im, T(0), 8) {
			t.Fatalf("trace[%d] = %v, want %v", i, trace[i], want)
		}
	}
}

func TestChoiPauliChannelOutputTraceIsIdentity(t *testing.T) {
	pauliTraceIsIdentity[float64](t)
	pauliTraceIsIdentity[float32](t)
}

// Route P: a single unitary gives the same Choi matrix by bits through either API.
func unitaryGatesMatch[T Float](t *testing.T) {
	t.Helper()
	z, o, s := ComplexZero[T](), ComplexOne[T](), sqrt(T(0.5))
	for _, u := range [][]Complex[T]{
		{o},
		{o, z, z, o},
		{z, o, o, z},
		{z, {Im: -1}, {Im: 1}, z},
		{o, z, z, {Re: -1}},
		{{Re: s}, {Re: s}, {Re: s}, {Re: -s}},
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
			if math.Float64bits(float64(a[i].Re)) != math.Float64bits(float64(b[i].Re)) ||
				math.Float64bits(float64(a[i].Im)) != math.Float64bits(float64(b[i].Im)) {
				t.Fatalf("unitary %v: entry %d differs by bits", u, i)
			}
		}
	}
}

func TestChoiKrausOfOneUnitaryMatchesByBits(t *testing.T) {
	unitaryGatesMatch[float64](t)
	unitaryGatesMatch[float32](t)
}

// Route P: f32 agrees with f64 within 64 eps of f32 on every value row.
func TestChoiF32AgreesWithF64(t *testing.T) {
	table := replayTable[float64]()
	n := 0
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		f64, ok := choiFunctions[float64]()[name]
		if !ok || row[table.Col("error")] != "-" {
			continue
		}
		i, field := ints(row[table.Col("ints")]), row[table.Col("args")]
		y64, err := f64("", i, args[float64](field))
		if err != nil {
			t.Fatal(err)
		}
		y32, err := choiFunctions[float32]()[name]("", i, args[float32](field))
		if err != nil {
			t.Fatal(err)
		}
		scale := 1.0
		for _, a := range args[float64](field) {
			scale = math.Max(scale, math.Abs(a))
		}
		if len(y32) != len(y64) {
			t.Fatalf("%s: mismatched result lengths", name)
		}
		for k, q := range y64 {
			if !within(math.Abs(float64(y32[k])-q), 64*eps[float32]()*math.Max(scale, math.Abs(q))) {
				t.Errorf("%s %v: entry %d: %g versus %g", name, i, k, y32[k], q)
			}
		}
		n++
	}
	if n != 24 {
		t.Fatalf("checked %d value rows, want 24", n)
	}
}

func replayChoi[T Float](t *testing.T) {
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
	_, failures := replayRows(replayTable[float64](), "choi_from_kraus", func(v string, i []int, a []float64) ([]float64, error) {
		y, err := choiFunctions[float64]()["choi_from_kraus"](v, i, a)
		for k := range y {
			y[k] *= 1 + 1e-6
		}
		return y, err
	})
	if len(failures) == 0 || !strings.HasPrefix(failureMessage(failures), "failed rows") {
		t.Fatalf("mutation escaped: %v", failures)
	}
}

func TestChoiShortOutputNamesOut(t *testing.T) {
	u := []Complex[float64]{ComplexOne[float64]()}
	for _, err := range []error{ChoiFromKraus(1, 1, u, nil), ChoiOfUnitary(1, u, nil), ChoiOutputTrace(1, 1, u, nil)} {
		if !errorMatches("InvalidInput:out", err) {
			t.Fatal(err)
		}
	}
	id := []Complex[float64]{ComplexOne[float64](), {}, {}, ComplexOne[float64]()}
	if !errorMatches("InvalidInput:out", ChoiOfUnitary(2, id, zeros[float64](1))) {
		t.Fatal("short unitary output")
	}
}
