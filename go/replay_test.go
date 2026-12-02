package diamond

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

// num parses nan, inf, -inf and shortest round-trip decimal text.
func num(field string) float64 {
	v, err := strconv.ParseFloat(field, 64)
	if err != nil {
		panic(err)
	}
	return v
}

// nums parses semicolon-separated numbers; a dash means no values.
func nums(field string) []float64 {
	v, err := fixture.Floats(field, ";")
	if err != nil {
		panic(err)
	}
	return v
}

// ints parses nonnegative integer arguments; a dash means none.
func ints(field string) []int {
	if field == "-" {
		return nil
	}
	parts := strings.Split(field, ";")
	out := make([]int, len(parts))
	for i, p := range parts {
		v, err := strconv.Atoi(p)
		if err != nil || v < 0 {
			panic("bad integer: " + p)
		}
		out[i] = v
	}
	return out
}

// args rounds the float arguments to T (fixture arguments are exactly f32 values).
func args[T Float](field string) []T {
	v := nums(field)
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

// within is err <= bound, false for NaN.
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// cm drops an unmatched last real value.
func cm[T Float](a []T) []Complex[T] {
	out := make([]Complex[T], len(a)/2)
	for i := range out {
		out[i] = NewComplex(a[2*i], a[2*i+1])
	}
	return out
}

func flat[T Float](z []Complex[T]) []T {
	out := make([]T, 2*len(z))
	for i, v := range z {
		out[2*i], out[2*i+1] = v.Re, v.Im
	}
	return out
}

// split cuts n to the slice length.
func split[T any](a []T, n int) ([]T, []T) {
	n = min(n, len(a))
	return a[:n], a[n:]
}

func zeros[T Float](n int) []Complex[T] { return make([]Complex[T], n) }

// closeValue checks |a-b| <= k eps max(1, |b|), using f64 differences.
func closeValue[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

// maxDiff is infinite for different lengths. NaN differences are ignored as by Rust f64::max.
func maxDiff[T Float](a []T, b []float64) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	m := 0.0
	for i, v := range a {
		d := math.Abs(float64(v) - b[i])
		if d > m {
			m = d
		}
	}
	return m
}

type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64 // Largest route O error in units of eps * scale; the bound is k.
}

type replayFunc[T Float] func(string, []int, []T) ([]T, error)

func replayTable[T Float](t *testing.T) *fixture.Table {
	t.Helper()
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

// errorMatches checks both the variant and input name, never the reason text.
func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	var e *NoValueError
	return want == "NoValue" && errors.As(err, &e)
}

// valueChecks preserves routes O and X: k eps scale, and that bound + max |x-o|.
func valueChecks[T Float](r []string, table *fixture.Table, y []T, report *replayReport) []string {
	o := nums(r[table.Col("o")])
	unit := eps[T]() * num(r[table.Col("scale")])
	bound := num(r[table.Col("k")]) * unit
	diff := maxDiff(y, o)
	report.worst = math.Max(report.worst, diff/unit)
	var failures []string
	if !within(diff, bound) {
		failures = append(failures, fmt.Sprintf("route O: error %e, bound %e (%d values, oracle %d)", diff, bound, len(y), len(o)))
	}
	if field := r[table.Col("x")]; field != "-" {
		x := nums(field)
		report.xRows++
		if !within(maxDiff(y, x), bound+maxDiff(x, o)) {
			failures = append(failures, fmt.Sprintf("route X: error %e", maxDiff(y, x)))
		}
	}
	return failures
}

// replayRows collects every failure, including missing functions, without stopping on a bad row.
func replayRows[T Float](table *fixture.Table, function string, f replayFunc[T]) (replayReport, []string) {
	var report replayReport
	var failures []string
	for _, r := range table.Rows {
		if r[table.Col("function")] != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s variant=%s case=%s ints=%s", function, r[table.Col("variant")], r[table.Col("case")], r[table.Col("ints")])
		y, err := f(r[table.Col("variant")], ints(r[table.Col("ints")]), args[T](r[table.Col("args")]))
		want := r[table.Col("error")]
		if want != "-" {
			report.errorRows++
			if !errorMatches(want, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, want, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
			continue
		}
		for _, failure := range valueChecks(r, table, y, &report) {
			failures = append(failures, at+": "+failure)
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	return report, failures
}

func failureMessage(failures []string) string {
	return fmt.Sprintf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
}

func finish(t *testing.T, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("%s", failureMessage(failures))
	}
}

// replay accepts every fixture argument shape through a function value; adapters handle output slices.
func replay[T Float](t *testing.T, function string, f replayFunc[T]) replayReport {
	t.Helper()
	report, failures := replayRows(replayTable[T](t), function, f)
	finish(t, failures)
	t.Logf("%s %T: %+v", function, T(0), report)
	return report
}

// replayMatrix adapts a dimension and complex input/output slices.
func replayMatrix[T Float](f func(int, []Complex[T], []Complex[T]) error, size func([]int) int) replayFunc[T] {
	return func(_ string, i []int, a []T) ([]T, error) {
		out := zeros[T](size(i))
		err := f(i[0], cm(a), out)
		return flat(out), err
	}
}

// replayMap adapts two dimensions and complex input/output slices.
func replayMap[T Float](f func(int, int, []Complex[T], []Complex[T]) error, size func([]int) int) replayFunc[T] {
	return func(_ string, i []int, a []T) ([]T, error) {
		out := zeros[T](size(i))
		err := f(i[0], i[1], cm(a), out)
		return flat(out), err
	}
}
