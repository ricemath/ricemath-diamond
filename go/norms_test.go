package diamond

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func normFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"trace_norm":    func(_ string, i []int, a []T) ([]T, error) { v, e := TraceNorm(i[0], cm(a)); return []T{v}, e },
		"operator_norm": func(_ string, i []int, a []T) ([]T, error) { v, e := OperatorNorm(i[0], cm(a)); return []T{v}, e },
		"helstrom_success": func(_ string, i []int, a []T) ([]T, error) {
			r, s := split(a[1:], 2*i[0]*i[0])
			v, e := HelstromSuccess(i[0], a[0], cm(r), cm(s))
			return []T{v}, e
		},
		"schatten_norm": func(_ string, i []int, a []T) ([]T, error) {
			m, p := split(a, len(a)-1)
			v, e := SchattenNorm(i[0], cm(m), p[0])
			return []T{v}, e
		},
		"state_fidelity": func(_ string, i []int, a []T) ([]T, error) {
			r, s := split(a, 2*i[0]*i[0])
			v, e := StateFidelity(i[0], cm(r), cm(s))
			return []T{v}, e
		},
	}
}
func replayNamed[T Float](t *testing.T, table *fixture.Table, functions map[string]replayFunc[T], counts map[string][3]int) {
	t.Helper()
	for name, want := range counts {
		r, failures := replayRows(table, name, functions[name])
		t.Logf("%s %T: %+v", name, T(0), r)
		if len(failures) > 0 {
			t.Error(failureMessage(failures))
		}
		if [3]int{r.rows, r.errorRows, r.xRows} != want {
			t.Errorf("%s: %+v, want %v", name, r, want)
		}
	}
}
func dataTable[T Float](name string) *fixture.Table {
	if is32[T]() {
		name += "_f32"
	}
	return must(fixture.Read("../tests/data/" + name + ".tsv"))
}
func replayNorms[T Float](t *testing.T) {
	replayNamed(t, replayTable[T](), normFunctions[T](), map[string][3]int{"trace_norm": {13, 2, 11}, "operator_norm": {13, 2, 11}, "helstrom_success": {15, 4, 11}})
	replayNamed(t, dataTable[T]("fidelity"), normFunctions[T](), map[string][3]int{"schatten_norm": {85, 5, 80}, "state_fidelity": {23, 7, 16}})
}
func TestTraceNormOperatorNormHelstromSuccessSchattenNormStateFidelityReplay(t *testing.T) {
	replayNorms[float64](t)
	replayNorms[float32](t)
}

func agreeFunctions(t *testing.T, f32 map[string]replayFunc[float32], f64 map[string]replayFunc[float64], want int) {
	t.Helper()
	table := replayTable[float32]()
	n := 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		f, ok := f32[name]
		if !ok || r[table.Col("error")] != "-" {
			continue
		}
		i, a := ints(r[table.Col("ints")]), r[table.Col("args")]
		y32 := must(f("", i, args[float32](a)))
		y64 := must(f64[name]("", i, args[float64](a)))
		if !within(maxDiff(y32, y64), 64*eps[float32]()*num(r[table.Col("scale")])) {
			t.Errorf("%s: %v versus %v", name, y32, y64)
		}
		n++
	}
	if n != want {
		t.Fatalf("checked %d rows, want %d", n, want)
	}
}
func TestNormsF32AgreesWithF64(t *testing.T) {
	agreeFunctions(t, normFunctions[float32](), normFunctions[float64](), 33)
}
func TestTraceNormErrorsFollowArgumentOrder(t *testing.T) {
	bad := []Complex[float64]{{Re: math.NaN()}}
	good := []Complex[float64]{{Re: 1}}
	for _, d := range []int{-1, 0, MaxDim + 1} {
		_, a := TraceNorm(d, bad)
		_, b := OperatorNorm(d, bad)
		_, c := HelstromSuccess(d, -0.5, bad, bad)
		for _, err := range []error{a, b, c} {
			if !errorMatches("InvalidInput:d", err) {
				t.Fatal(err)
			}
		}
	}
	for _, w := range []float64{-0.5, 1.5, math.NaN(), math.Inf(1)} {
		_, err := HelstromSuccess(1, w, bad, bad)
		if !errorMatches("InvalidInput:prior", err) {
			t.Fatal(err)
		}
	}
	for _, tc := range []struct {
		r, s []Complex[float64]
		name string
	}{{bad, bad, "rho"}, {good, bad, "sigma"}} {
		_, err := HelstromSuccess(1, 0.5, tc.r, tc.s)
		if !errorMatches("InvalidInput:"+tc.name, err) {
			t.Fatal(err)
		}
	}
}
