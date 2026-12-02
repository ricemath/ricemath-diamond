package diamond

import (
	"errors"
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

func TestReplayHelpers(t *testing.T) {
	if !math.IsNaN(num("nan")) || !math.IsInf(num("inf"), 1) || !math.IsInf(num("-inf"), -1) {
		t.Fatal("special numbers")
	}
	if len(nums("-"))+len(ints("-")) != 0 || ints("2;3")[1] != 3 {
		t.Fatal("lists")
	}
	z := cm(args[float64]("1;2;3;4;5"))
	if len(z) != 2 || maxDiff(flat(z), []float64{1, 2, 3, 4}) > 0 {
		t.Fatal(z)
	}
	left, right := split([]int{1, 2, 3}, 5)
	if len(left) != 3 || len(right) != 0 || len(zeros[float32](3)) != 3 {
		t.Fatal("slices")
	}
	if within(math.NaN(), 1) || !math.IsInf(maxDiff([]float64{1}, nil), 1) || !closeValue(1.0, 1.0, 0) || closeValue(float32(1), float32(1.5), 4) {
		t.Fatal("bounds")
	}
	if maxDiff([]float64{math.NaN()}, []float64{0}) > 0 {
		t.Fatal("Rust max semantics")
	}
	_, failures := replayRows(replayTable[float64](t), "absent_function", choiFunctions[float64]()["choi_from_kraus"])
	if len(failures) != 1 {
		t.Fatal("missing rows accepted")
	}
	for _, c := range []struct {
		want string
		err  error
		ok   bool
	}{
		{"InvalidInput:u", &InvalidInputError{Name: "u"}, true},
		{"InvalidInput:u", &InvalidInputError{Name: "out"}, false},
		{"NoValue", &NoValueError{}, true},
		{"NoValue", &InvalidInputError{}, false},
	} {
		if errorMatches(c.want, c.err) != c.ok {
			t.Fatal(c)
		}
	}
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

func TestChoiF32AgreesWithF64(t *testing.T) {
	table := replayTable[float64](t)
	f32, f64 := choiFunctions[float32](), choiFunctions[float64]()
	n := 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		f, ok := f32[name]
		if !ok || r[table.Col("error")] != "-" {
			continue
		}
		i, a := ints(r[table.Col("ints")]), r[table.Col("args")]
		p, e32 := f("-", i, args[float32](a))
		q, e64 := f64[name]("-", i, args[float64](a))
		if e32 != nil || e64 != nil || len(p) != len(q) {
			t.Fatal(e32, e64)
		}
		scale := 1.0
		for _, x := range args[float64](a) {
			scale = math.Max(scale, math.Abs(x))
		}
		for k := range p {
			if !within(math.Abs(float64(p[k])-q[k]), 64*eps[float32]()*math.Max(scale, math.Abs(q[k]))) {
				t.Fatalf("%s %v entry %d", name, i, k)
			}
		}
		n++
	}
	if n != 24 {
		t.Fatal(n)
	}
}

func TestChoiValidationOrderAndOutputTail(t *testing.T) {
	bad := []Complex[float64]{NewComplex(math.NaN(), 0)}
	for _, c := range []struct {
		want string
		err  error
	}{
		{"d_in", ChoiFromKraus(0, 0, bad, nil)},
		{"d_out", ChoiFromKraus(1, 0, bad, nil)},
		{"d_out", ChoiFromKraus(16, 2, bad, nil)},
		{"kraus", ChoiFromKraus(1, 1, bad, nil)},
		{"d", ChoiOfUnitary(5, bad, nil)},
		{"u", ChoiOfUnitary(1, bad, nil)},
		{"j", ChoiOutputTrace(1, 1, bad, nil)},
	} {
		var e *InvalidInputError
		if !errors.As(c.err, &e) || e.Name != c.want {
			t.Fatal(c)
		}
	}
	for name, f := range []func([]Complex[float64]) error{
		func(out []Complex[float64]) error {
			return ChoiFromKraus(1, 1, []Complex[float64]{ComplexOne[float64]()}, out)
		},
		func(out []Complex[float64]) error {
			return ChoiOfUnitary(1, []Complex[float64]{ComplexOne[float64]()}, out)
		},
		func(out []Complex[float64]) error {
			return ChoiOutputTrace(1, 1, []Complex[float64]{ComplexOne[float64]()}, out)
		},
	} {
		out := []Complex[float64]{{}, {Re: 7, Im: 9}}
		if err := f(out); err != nil || !closeValue(out[0].Re, 1.0, 0) || !closeValue(out[1].Re, 7.0, 0) || !closeValue(out[1].Im, 9.0, 0) {
			t.Fatal(name, out, err)
		}
	}
}
