package diamond

import (
	"strings"
	"testing"

	"ricemath.com/diamond/internal/fixture"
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
	if is32[T]() {
		file += "_f32"
	}
	path := "testdata/" + file + ".tsv"
	if !strings.HasPrefix(file, "fixtures/") {
		path = repoPath(t, "tests/"+file+".tsv")
	}
	table := must(fixture.Read(path))
	for name, count := range counts {
		report, failures := replayRows(table, name, func(v string, i []int, a []T) ([]T, error) { return call(name, v, i, a) })
		t.Logf("%s %T: %+v", name, T(0), report)
		if report.rows != count || len(failures) > 0 {
			t.Errorf("want %d rows; %+v; %s", count, report, failureMessage(failures))
		}
	}
}

func allNormsPauliReplay[T Float](t *testing.T) {
	call := func(n, _ string, i []int, a []T) ([]T, error) { return replayNorm(n, i, a) }
	replayGroup(t, "fixtures/values", map[string]int{"trace_norm": 13, "operator_norm": 13, "helstrom_success": 15}, call)
	replayGroup(t, "data/fidelity", map[string]int{"schatten_norm": 85, "state_fidelity": 23}, call)
	replayGroup(t, "fixtures/values", map[string]int{"pauli_diagonal_diamond": 10, "pauli_channel_diamond": 10, "qubit_ptm_diamond": 10, "depolarizing_diamond": 12}, replayPauli[T])
	replayGroup(t, "data/weyl", map[string]int{"weyl_channel_diamond": 10, "dephasing_diamond": 10, "weyl_channel_choi": 10}, replayPauli[T])
}

func TestTraceNormOperatorNormHelstromSuccessSchattenNormStateFidelityPauliDiagonalDiamondPauliChannelDiamondQubitPtmDiamondDepolarizingDiamondDephasingDiamondWeylReplay(t *testing.T) {
	allNormsPauliReplay[float32](t)
	allNormsPauliReplay[float64](t)
}

func TestTraceNormErrorsFollowArgumentOrder(t *testing.T) {
	for d, name := range map[int]string{0: "d", 1: "a"} {
		_, err := TraceNorm[float64](d, nil)
		if !errorMatches("InvalidInput:"+name, err) {
			t.Fatal(name, err)
		}
	}
}
