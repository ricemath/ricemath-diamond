package diamond

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func normFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"trace_norm":    func(_ string, i []int, a []T) ([]T, error) { return scalarResult(TraceNorm(i[0], cm(a))) },
		"operator_norm": func(_ string, i []int, a []T) ([]T, error) { return scalarResult(OperatorNorm(i[0], cm(a))) },
		"helstrom_success": func(_ string, i []int, a []T) ([]T, error) {
			r, s := split(a[1:], 2*i[0]*i[0])
			return scalarResult(HelstromSuccess(i[0], a[0], cm(r), cm(s)))
		},
		"schatten_norm": func(_ string, i []int, a []T) ([]T, error) {
			m, p := split(a, len(a)-1)
			return scalarResult(SchattenNorm(i[0], cm(m), p[0]))
		},
		"state_fidelity": func(_ string, i []int, a []T) ([]T, error) {
			r, s := split(a, 2*i[0]*i[0])
			return scalarResult(StateFidelity(i[0], cm(r), cm(s)))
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

func normProperties[T Float](t *testing.T) {
	t.Helper()
	table := replayTable[T]()
	n := 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		if (name != "trace_norm" && name != "operator_norm") || r[table.Col("error")] != "-" {
			continue
		}
		d := ints(r[table.Col("ints")])[0]
		a := cm(args[T](r[table.Col("args")]))
		tr, op := must(TraceNorm(d, a)), must(OperatorNorm(d, a))
		if tr < op {
			t.Fatal("norm order")
		}
		for _, k := range []int{-40, 3, 40} {
			scaled := make([]Complex[T], len(a))
			for i, z := range a {
				scaled[i] = NewComplex(scalePow2(z.Re, k), scalePow2(z.Im, k))
			}
			if math.Float64bits(float64(must(TraceNorm(d, scaled)))) != math.Float64bits(float64(scalePow2(tr, k))) || math.Float64bits(float64(must(OperatorNorm(d, scaled)))) != math.Float64bits(float64(scalePow2(op, k))) {
				t.Fatal("power-of-two homogeneity")
			}
		}
		n++
	}
	if n != 22 {
		t.Fatal(n)
	}
	rho := []Complex[T]{{Re: 0.5}, {Re: 0.125, Im: -0.25}, {Re: 0.125, Im: 0.25}, {Re: 0.5}}
	zero, one := []Complex[T]{{Re: 1}, {}, {}, {}}, []Complex[T]{{}, {}, {}, {Re: 1}}
	for _, w := range []T{0, 0.3, 1} {
		if !closeValue(must(HelstromSuccess(2, w, rho, rho)), fmax(w, 1-w), 16) || !closeValue(must(HelstromSuccess(2, w, zero, one)), T(1), 8) {
			t.Fatal("state discrimination")
		}
	}
	negative := []Complex[T]{{Re: -2}}
	if !closeValue(must(HelstromSuccess(1, T(1), negative, negative)), T(1), 0) {
		t.Fatal("clamp")
	}
}

func TestTraceNormPowerOfTwoHomogeneityAndNormOrderHelstromSuccessStates(t *testing.T) {
	normProperties[float64](t)
	normProperties[float32](t)
}

func TestSchattenNormTraceFrobeniusAndMonotonicity(t *testing.T) {
	table := dataTable[float64]("fidelity")
	n := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != "schatten_norm" || r[table.Col("error")] != "-" {
			continue
		}
		d := ints(r[table.Col("ints")])[0]
		a := args[float64](r[table.Col("args")])
		m := cm(a[:len(a)-1])
		p := a[len(a)-1]
		s := must(SchattenNorm(d, m, p))
		want := s
		switch p {
		case 1:
			want = must(TraceNorm(d, m))
			n++
		case 2:
			want = 0
			for _, z := range m {
				want += z.NormSqr()
			}
			want = math.Sqrt(want)
			n++
		}
		if !within(math.Abs(s-want), 64*eps[float64]()*math.Max(math.Abs(want), math.SmallestNonzeroFloat64)) {
			t.Fatal("trace/Frobenius", r)
		}
		prev := math.Inf(1)
		op := must(OperatorNorm(d, m))
		for _, q := range []float64{1, 2, 3, 8, 64} {
			v := must(SchattenNorm(d, m, q))
			if v > prev*(1+16*eps[float64]()) || v < op*(1-16*eps[float64]()) {
				t.Fatal("Schatten order", r)
			}
			prev = v
		}
	}
	if n != 32 {
		t.Fatal(n)
	}
}

func TestStateFidelityProperties(t *testing.T) {
	table := dataTable[float64]("fidelity")
	pure := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != "state_fidelity" || r[table.Col("error")] != "-" {
			continue
		}
		d := ints(r[table.Col("ints")])[0]
		a, b := split(args[float64](r[table.Col("args")]), 2*d*d)
		rho, sigma := cm(a), cm(b)
		f, g := must(StateFidelity(d, rho, sigma)), must(StateFidelity(d, sigma, rho))
		tol := 1e-6
		if r[table.Col("case")] == "generic" {
			tol = 256 * eps[float64]()
		}
		tr, overlap := 0.0, 0.0
		diff := make([]Complex[float64], len(rho))
		for i, z := range rho {
			diff[i] = z.Sub(sigma[i])
			overlap += float64(z.Re*sigma[i].Re) + float64(z.Im*sigma[i].Im)
			if i/d == i%d {
				tr += z.Re
			}
		}
		same := must(StateFidelity(d, rho, rho))
		dist := must(TraceNorm(d, diff)) / 2
		if math.Abs(f-g) > tol || math.Abs(same-tr*tr) > tol || 1-math.Sqrt(f) > dist+tol || dist > math.Sqrt(math.Max(0, 1-f))+tol {
			t.Fatal("fidelity properties", r)
		}
		if r[table.Col("case")] == "pure" {
			pure++
			if math.Abs(f-overlap) > tol {
				t.Fatal("pure overlap", r)
			}
		}
	}
	if pure != 4 {
		t.Fatal(pure)
	}
}

func scalarResult[T Float](v T, err error) ([]T, error) { return []T{v}, err }
