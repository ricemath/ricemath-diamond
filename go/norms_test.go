package diamond

import (
	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
	"math"
	"testing"
)

func scalarResult[T Float](v T, err error) ([]T, error) { return []T{v}, err }
func replayNorm[T Float](name string, i []int, a []T) ([]T, error) {
	d := i[0]
	r, s := split(a, 2*d*d)
	switch name {
	case "trace_norm":
		return scalarResult(TraceNorm(d, cm(a)))
	case "operator_norm":
		return scalarResult(OperatorNorm(d, cm(a)))
	case "helstrom_success":
		r, s = split(a[1:], 2*d*d)
		return scalarResult(HelstromSuccess(d, a[0], cm(r), cm(s)))
	case "schatten_norm":
		return scalarResult(SchattenNorm(d, cm(a), a[len(a)-1]))
	default:
		return scalarResult(StateFidelity(d, cm(r), cm(s)))
	}
}
func replayGroup[T Float](t *testing.T, file string, counts map[string]int, call func(string, string, []int, []T) ([]T, error)) {
	t.Helper()
	if is32[T]() {
		file += "_f32"
	}
	table := must(fixture.Read("../tests/" + file + ".tsv"))
	for name, count := range counts {
		report, failures := replayRows(table, name, func(v string, i []int, a []T) ([]T, error) { return call(name, v, i, a) })
		t.Logf("%s %T: %+v", name, T(0), report)
		if report.rows != count || len(failures) > 0 {
			t.Errorf("want %d rows; %+v; %s", count, report, failureMessage(failures))
		}
	}
}
func normsReplay[T Float](t *testing.T) {
	call := func(n, _ string, i []int, a []T) ([]T, error) { return replayNorm(n, i, a) }
	replayGroup(t, "fixtures/values", map[string]int{"trace_norm": 13, "operator_norm": 13, "helstrom_success": 15}, call)
	replayGroup(t, "data/fidelity", map[string]int{"schatten_norm": 85, "state_fidelity": 23}, call)
}
func TestTraceNormOperatorNormHelstromSuccessSchattenNormStateFidelityReplay(t *testing.T) {
	normsReplay[float32](t)
	normsReplay[float64](t)
}
func TestTraceNormErrorsFollowArgumentOrder(t *testing.T) {
	bad, good := []Complex[float64]{{Re: math.NaN()}}, []Complex[float64]{{Re: 1}}
	for _, c := range []struct {
		name  string
		value float64
		err   error
	}{
		{"d", 0, resultError(TraceNorm(0, bad))},
		{"a", 0, resultError(TraceNorm(1, bad))},
		{"d", 0, resultError(HelstromSuccess(0, math.NaN(), bad, bad))},
		{"prior", 0, resultError(HelstromSuccess(1, math.NaN(), bad, bad))},
		{"rho", 0, resultError(HelstromSuccess(1, 0.5, bad, bad))},
		{"sigma", 0, resultError(HelstromSuccess(1, 0.5, good, bad))},
		{"a", 0, resultError(SchattenNorm(1, bad, math.NaN()))},
	} {
		if !errorMatches("InvalidInput:"+c.name, c.err) {
			t.Fatal(c.name, c.err)
		}
	}
}
