//go:build cgo

package diamondcgo

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"math"
	"os"
	"reflect"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"testing"

	diamond "github.com/ricemath/ricemath-diamond-rust/go"
	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

type functions struct{ go64, c64, go32, c32 any }

var covered = map[string]functions{
	"pauli_diagonal_diamond":             {diamond.PauliDiagonalDiamond[float64], PauliDiagonalDiamond, diamond.PauliDiagonalDiamond[float32], PauliDiagonalDiamondF32},
	"pauli_channel_diamond":              {diamond.PauliChannelDiamond[float64], PauliChannelDiamond, diamond.PauliChannelDiamond[float32], PauliChannelDiamondF32},
	"qubit_ptm_diamond":                  {diamond.QubitPtmDiamond[float64], QubitPtmDiamond, diamond.QubitPtmDiamond[float32], QubitPtmDiamondF32},
	"depolarizing_diamond":               {diamond.DepolarizingDiamond[float64], DepolarizingDiamond, diamond.DepolarizingDiamond[float32], DepolarizingDiamondF32},
	"unitary_diamond_from_phases":        {diamond.UnitaryDiamondFromPhases[float64], UnitaryDiamondFromPhases, diamond.UnitaryDiamondFromPhases[float32], UnitaryDiamondFromPhasesF32},
	"unitary_diamond_qubit":              {diamond.UnitaryDiamondQubit[float64], UnitaryDiamondQubit, diamond.UnitaryDiamondQubit[float32], UnitaryDiamondQubitF32},
	"unitary_discrimination_from_phases": {diamond.UnitaryDiscriminationFromPhases[float64], UnitaryDiscriminationFromPhases, diamond.UnitaryDiscriminationFromPhases[float32], UnitaryDiscriminationFromPhasesF32},
	"unitary_discrimination_qubit":       {diamond.UnitaryDiscriminationQubit[float64], UnitaryDiscriminationQubit, diamond.UnitaryDiscriminationQubit[float32], UnitaryDiscriminationQubitF32},
	"hermitian_eigenvalues":              {diamond.HermitianEigenvalues[float64], HermitianEigenvalues, diamond.HermitianEigenvalues[float32], HermitianEigenvaluesF32},
	"hermitian_eigen":                    {diamond.HermitianEigen[float64], HermitianEigen, diamond.HermitianEigen[float32], HermitianEigenF32},
	"psd_sqrt":                           {diamond.PsdSqrt[float64], PsdSqrt, diamond.PsdSqrt[float32], PsdSqrtF32},
	"trace_norm":                         {diamond.TraceNorm[float64], TraceNorm, diamond.TraceNorm[float32], TraceNormF32},
	"operator_norm":                      {diamond.OperatorNorm[float64], OperatorNorm, diamond.OperatorNorm[float32], OperatorNormF32},
	"helstrom_success":                   {diamond.HelstromSuccess[float64], HelstromSuccess, diamond.HelstromSuccess[float32], HelstromSuccessF32},
	"choi_from_kraus":                    {diamond.ChoiFromKraus[float64], ChoiFromKraus, diamond.ChoiFromKraus[float32], ChoiFromKrausF32},
	"choi_of_unitary":                    {diamond.ChoiOfUnitary[float64], ChoiOfUnitary, diamond.ChoiOfUnitary[float32], ChoiOfUnitaryF32},
	"choi_output_trace":                  {diamond.ChoiOutputTrace[float64], ChoiOutputTrace, diamond.ChoiOutputTrace[float32], ChoiOutputTraceF32},
	"diamond_bounds":                     {diamond.NewDiamondBounds[float64], NewDiamondBounds, diamond.NewDiamondBounds[float32], NewDiamondBoundsF32},
	"diamond_distance_bounds":            {diamond.DistanceBounds[float64], DistanceBounds, diamond.DistanceBounds[float32], DistanceBoundsF32},
	"diamond_lower_at":                   {diamond.LowerAt[float64], LowerAt, diamond.LowerAt[float32], LowerAtF32},
	"diamond_lower_product":              {diamond.LowerProduct[float64], LowerProduct, diamond.LowerProduct[float32], LowerProductF32},
	"pauli_twirl":                        {diamond.PauliTwirl[float64], PauliTwirl, diamond.PauliTwirl[float32], PauliTwirlF32},
	"average_gate_fidelity":              {diamond.AverageGateFidelity[float64], AverageGateFidelity, diamond.AverageGateFidelity[float32], AverageGateFidelityF32},
}

func numbers(s string) []float64 {
	v, err := fixture.Floats(s, ";")
	if err != nil {
		panic(err)
	}
	return v
}

func integer(s string) int {
	v, err := strconv.Atoi(s)
	if err != nil {
		panic(err)
	}
	return v
}

func complexes(a []float64) []diamond.Complex[float64] {
	z := make([]diamond.Complex[float64], len(a)/2)
	for i := range z {
		z[i] = diamond.NewComplex(a[2*i], a[2*i+1])
	}
	return z
}
func cut(a []float64, n int) (head, tail []float64) { n = min(n, len(a)); return a[:n], a[n:] }

// asError converts a non-nil reflected error result, with a checked assertion.
func asError(v reflect.Value) error {
	if err, ok := v.Interface().(error); ok {
		return err
	}
	return fmt.Errorf("value of type %s is not an error", v.Type())
}

func flatten(v reflect.Value) []float64 {
	switch {
	case v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64:
		return []float64{v.Float()}
	case v.Kind() == reflect.Struct:
		return append(flatten(v.Field(0)), flatten(v.Field(1))...)
	case v.Kind() == reflect.Slice:
		var out []float64
		for i := 0; i < v.Len(); i++ {
			out = append(out, flatten(v.Index(i))...)
		}
		return out
	default:
		panic("unexpected result")
	}
}

func convert(v reflect.Value, t reflect.Type) reflect.Value {
	if v.Type().ConvertibleTo(t) {
		return v.Convert(t)
	}
	out := reflect.New(t).Elem()
	switch {
	case t.Kind() == reflect.Slice:
		out = reflect.MakeSlice(t, v.Len(), v.Len())
		for i := 0; i < v.Len(); i++ {
			out.Index(i).Set(convert(v.Index(i), t.Elem()))
		}
	case t.Kind() == reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			out.Field(i).Set(convert(v.Field(i), t.Field(i).Type))
		}
	default:
		panic("unexpected input")
	}
	return out
}

func scalarInputs(name string, d int, a []float64) []any {
	z := complexes(a)
	var in []any
	switch name {
	case "pauli_diagonal_diamond":
		in = []any{d, a}
	case "pauli_channel_diamond":
		x, y := cut(a, 1<<(2*d))
		in = []any{d, x, y}
	case "qubit_ptm_diamond":
		x, y := cut(a, 3)
		in = []any{x, y}
	case "depolarizing_diamond":
		in = []any{d, a[0], a[1]}
	case "unitary_diamond_from_phases":
		in = []any{a}
	case "unitary_discrimination_from_phases":
		in = []any{a[0], a[1:]}
	case "unitary_diamond_qubit":
		x, y := cut(a, 8)
		in = []any{complexes(x), complexes(y)}
	case "unitary_discrimination_qubit":
		x, y := cut(a[1:], 8)
		in = []any{a[0], complexes(x), complexes(y)}
	case "trace_norm", "operator_norm", "average_gate_fidelity":
		in = []any{d, z}
	case "helstrom_success":
		x, y := cut(a[1:], 2*d*d)
		in = []any{d, a[0], complexes(x), complexes(y)}
	default:
		panic(name)
	}
	return in
}

func inputs(name string, d, e int, a []float64) (in []any, output, n int) {
	z := complexes(a)
	matrix := make([]diamond.Complex[float64], 256)
	values := make([]float64, 256)
	output, n = -1, 0
	switch name {
	case "hermitian_eigenvalues":
		in = []any{d, z, values}
		output, n = 2, min(d, 16)
	case "hermitian_eigen":
		in = []any{d, z, values, matrix}
		output, n = 2, min(d, 16)
	case "psd_sqrt":
		in = []any{d, z, matrix}
		output, n = 2, min(d, 16)*min(d, 16)
	case "choi_from_kraus":
		in = []any{d, e, z, matrix}
		output, n = 3, min(d*e, 16)*min(d*e, 16)
	case "choi_of_unitary":
		in = []any{d, z, matrix}
		output, n = 2, min(d*d, 16)*min(d*d, 16)
	case "choi_output_trace":
		in = []any{d, e, z, matrix}
		output, n = 3, min(d, 16)*min(d, 16)
	case "diamond_bounds":
		in = []any{d, e, z}
	case "diamond_distance_bounds", "diamond_lower_at", "diamond_lower_product":
		x, y := cut(a, 2*d*d*e*e)
		in = []any{d, e, complexes(x), complexes(y)}
	case "pauli_twirl":
		in = []any{d, z, values}
		output, n = 2, 1<<(2*d)
	default:
		in = scalarInputs(name, d, a)
	}
	return in, output, n
}

// call adapts fixture argument shapes to either precision and either implementation.
func call(name string, f any, ints string, a []float64) ([]float64, error) {
	var d, e int
	if ints != "-" {
		p := strings.Split(ints, ";")
		d = integer(p[0])
		if len(p) > 1 {
			e = integer(p[1])
		}
	}
	in, output, n := inputs(name, d, e, a)
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		args[i] = convert(reflect.ValueOf(v), fn.Type().In(i))
	}
	out := fn.Call(args)
	last := out[len(out)-1]
	if !last.IsNil() {
		return nil, asError(last)
	}
	if output >= 0 {
		return flatten(args[output].Slice(0, n)), nil
	}
	return flatten(out[0]), nil
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var input *diamond.InvalidInputError
	var noValue *diamond.NoValueError
	if errors.As(err, &input) {
		if input.Reason == "" {
			return "missing reason"
		}
		return "InvalidInput:" + input.Name
	}
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

// Given all ABI fixture rows, both implementations must meet the oracle and pairwise bounds.
func TestAgreement(t *testing.T) {
	for _, precision := range []int{64, 32} {
		t.Run(fmt.Sprint(precision), func(t *testing.T) {
			file, eps := "values.tsv", 0x1p-52
			if precision == 32 {
				file, eps = "values_f32.tsv", 0x1p-23
			}
			table, err := fixture.Read("../../tests/fixtures/" + file)
			if err != nil {
				t.Fatal(err)
			}
			counts := map[string]int{}
			equal, good := 0, 0
			for _, row := range table.Rows {
				name := row[table.Col("function")]
				fs, ok := covered[name]
				if !ok {
					continue
				}
				counts[name]++
				t.Run(name+"/"+strings.Join(row[1:4], "/"), func(t *testing.T) {
					g, c := fs.go64, fs.c64
					if precision == 32 {
						g, c = fs.go32, fs.c32
					}
					a, i := numbers(row[table.Col("args")]), row[table.Col("ints")]
					x, ge := call(name, g, i, a)
					y, ce := call(name, c, i, a)
					want := row[table.Col("error")]
					if errorKind(ge) != want || errorKind(ce) != want {
						t.Fatalf("want %s; Go %v; cgo %v", want, ge, ce)
					}
					if want != "-" {
						return
					}
					oracle := numbers(row[table.Col("o")])
					bound := numbers(row[table.Col("k")])[0] * eps * numbers(row[table.Col("scale")])[0]
					if len(x) != len(oracle) || len(y) != len(oracle) {
						t.Fatal("result length")
					}
					bits := true
					for j, o := range oracle {
						if !(math.Abs(x[j]-o) <= bound && math.Abs(y[j]-o) <= bound && math.Abs(x[j]-y[j]) <= 2*bound) {
							t.Errorf("entry %d Go %g cgo %g oracle %g bound %g", j, x[j], y[j], o, bound)
						}
						bits = bits && math.Float64bits(x[j]) == math.Float64bits(y[j])
					}
					good++
					if bits {
						equal++
					}
				})
			}
			for name := range covered {
				if counts[name] == 0 {
					t.Error("no rows", name)
				}
			}
			t.Logf("equal bits: %d/%d value rows; %d functions", equal, good, len(counts))
		})
	}
}

// Given eight simultaneous callers, each must retain its own result and error details.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for g := 0; g < 8; g++ {
		wg.Add(1)
		go func(g int) {
			defer wg.Done()
			for k := 0; k < 20; k++ {
				if g%2 == 0 {
					y, err := DepolarizingDiamond(g+1, 0, float64(g)/8)
					want, ge := diamond.DepolarizingDiamond(g+1, 0.0, float64(g)/8)
					if err != nil || ge != nil || !(math.Abs(y-want) <= 0x1p-48) {
						t.Errorf("caller %d: %g %v", g, y, err)
					}
				} else {
					var ge, ce error
					switch g {
					case 1:
						_, ge = diamond.DepolarizingDiamond[float64](-1, 0, 0)
						_, ce = DepolarizingDiamond(-1, 0, 0)
					case 3:
						_, ge = diamond.UnitaryDiscriminationFromPhases[float64](-1, nil)
						_, ce = UnitaryDiscriminationFromPhases(-1, nil)
					case 5:
						_, ge = diamond.TraceNorm[float64](1, nil)
						_, ce = TraceNorm(1, nil)
					case 7:
						ge = diamond.PsdSqrt[float64](1, []diamond.Complex[float64]{{Re: 1}}, nil)
						ce = PsdSqrt(1, []diamond.Complex[float64]{{Re: 1}}, nil)
					}
					if errorKind(ce) != errorKind(ge) || errorKind(ce) == "-" {
						t.Errorf("caller %d: Go %v cgo %v", g, ge, ce)
					}
				}
			}
		}(g)
	}
	wg.Wait()
}

func firstGood(b *testing.B, name string) (values []float64, ints string) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[table.Col("function")] == name && r[table.Col("error")] == "-" {
			return numbers(r[table.Col("args")]), r[table.Col("ints")]
		}
	}
	b.Fatal("missing fixture")
	return nil, ""
}

func benchPhases(b *testing.B, f func(float64, []float64) (float64, error)) {
	a, _ := firstGood(b, "unitary_discrimination_from_phases")
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(a[0], a[1:]); err != nil {
			b.Fatal(err)
		}
	}
}

func benchChoi(b *testing.B, f func(int, int, []diamond.Complex[float64], []diamond.Complex[float64]) error) {
	a, ints := firstGood(b, "choi_from_kraus")
	p := strings.Split(ints, ";")
	d, e := integer(p[0]), integer(p[1])
	z := complexes(a)
	out := make([]diamond.Complex[float64], d*d*e*e)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if err := f(d, e, z, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkUnitaryDiscriminationFromPhasesGo(b *testing.B) {
	benchPhases(b, diamond.UnitaryDiscriminationFromPhases[float64])
}

func BenchmarkUnitaryDiscriminationFromPhasesCgo(b *testing.B) {
	benchPhases(b, UnitaryDiscriminationFromPhases)
}
func BenchmarkChoiFromKrausGo(b *testing.B)  { benchChoi(b, diamond.ChoiFromKraus[float64]) }
func BenchmarkChoiFromKrausCgo(b *testing.B) { benchChoi(b, ChoiFromKraus) }

// Given every declared cgo function, when replaying native core rows in both
// precisions, then every output bit (including eigenvectors) and error field agrees.
func TestNativeReplay(t *testing.T) {
	source, err := os.ReadFile("../../wasm/src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	names := regexp.MustCompile(`c"([a-z_]+)"`).FindAllStringSubmatch(strings.Split(string(source), "];\n")[0], -1)
	// The gate generates this transcript before running the Go suite.
	data, err := os.ReadFile("../../target/python/fixture_results.tsv")
	if err != nil {
		t.Fatal("native fixture_results transcript required:", err)
	}
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	if lines[len(lines)-1] != fmt.Sprintf("END %d", len(lines)-1) {
		t.Fatal("missing or incorrect END count")
	}
	seen := map[string]bool{}
	for _, line := range lines[:len(lines)-1] {
		replayNativeRow(t, strings.Split(line, "\t"), names, seen)
	}
	for name := range covered {
		for _, precision := range []string{"f64", "f32"} {
			if !seen[precision+":"+name] {
				t.Error("no successful native replay", precision, name)
			}
		}
	}
}

func replayNativeRow(t *testing.T, fields []string, names [][]string, seen map[string]bool) {
	t.Helper()
	if len(fields) != 8 || fields[0] != "R" {
		t.Fatal("malformed native record")
	}
	number := integer(fields[2])
	if number < 0 || number >= len(names) {
		t.Fatal("unknown native function", number)
	}
	name := names[number][1]
	fs, ok := covered[name]
	if !ok {
		return
	} // Not declared by the cgo package.
	f := fs.c64
	if fields[1] == "f32" {
		f = fs.c32
	} else if fields[1] != "f64" {
		t.Fatal("unknown precision", fields[1])
	}
	d, e, a := nativeArguments(name, replayNumbers(t, fields[4]))
	got, gotErr := nativeResult(name, f, d, e, a)
	code := integer(fields[6])
	wantError := "-"
	switch code & 255 {
	case 1:
		wantError = "InvalidInput:" + fields[7]
	case 2:
		wantError = "NoValue"
	case 0:
	default:
		t.Fatal("unexpected native error class", code)
	}
	if errorKind(gotErr) != wantError {
		t.Fatalf("%s %s %s: %v, native %s", fields[1], name, fields[3], gotErr, wantError)
	}
	if gotErr != nil {
		return
	}
	want := replayNumbers(t, fields[5])
	if len(got) != len(want) {
		t.Fatalf("%s: output length %d, native %d", name, len(got), len(want))
	}
	for i := range got {
		if math.Float64bits(got[i]) != math.Float64bits(want[i]) {
			t.Fatalf("%s %s %s entry %d: bits %016x, native %016x", fields[1], name, fields[3], i, math.Float64bits(got[i]), math.Float64bits(want[i]))
		}
	}
	seen[fields[1]+":"+name] = true
}

func nativeArguments(name string, a []float64) (d, e int, values []float64) {
	prefix := 0
	switch name {
	case "pauli_diagonal_diamond", "pauli_channel_diamond", "depolarizing_diamond",
		"hermitian_eigenvalues", "hermitian_eigen", "psd_sqrt", "trace_norm", "operator_norm",
		"helstrom_success", "choi_of_unitary", "pauli_twirl", "average_gate_fidelity":
		d, prefix = int(a[0]), 1
	case "choi_from_kraus", "choi_output_trace", "diamond_bounds", "diamond_distance_bounds", "diamond_lower_at", "diamond_lower_product":
		d, e, prefix = int(a[0]), int(a[1]), 2
	}
	a = a[prefix:]
	// Remove the numbered call's length prefix on a nonfinal list.
	switch name {
	case "pauli_channel_diamond", "qubit_ptm_diamond", "unitary_diamond_qubit", "diamond_distance_bounds", "diamond_lower_at", "diamond_lower_product":
		a = a[1:]
	case "unitary_discrimination_qubit", "helstrom_success":
		a = append(a[:1], a[2:]...)
	}
	return d, e, a
}

func nativeResult(name string, f any, d, e int, a []float64) ([]float64, error) {
	in, output, n := inputs(name, d, e, a)
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, len(in))
	for i, v := range in {
		args[i] = convert(reflect.ValueOf(v), fn.Type().In(i))
	}
	out := fn.Call(args)
	if last := out[len(out)-1]; !last.IsNil() {
		return nil, asError(last)
	}
	if output < 0 {
		return flatten(out[0]), nil
	}
	got := flatten(args[output].Slice(0, n))
	if name == "hermitian_eigen" {
		got = append(got, flatten(args[3].Slice(0, n*n))...)
	}
	return got, nil
}

// Given cgo declarations, when the replay table is inspected, then no export is omitted.
func TestCgoFunctionInventory(t *testing.T) {
	file, err := parser.ParseFile(token.NewFileSet(), "diamondcgo.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	declared := map[string]bool{}
	for _, decl := range file.Decls {
		if fn, ok := decl.(*ast.FuncDecl); ok && fn.Name.IsExported() && fn.Recv == nil {
			declared[fn.Name.Name] = true
		}
	}
	for _, fs := range covered {
		for _, f := range []any{fs.c64, fs.c32} {
			full := runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name()
			name := full[strings.LastIndex(full, ".")+1:]
			if !declared[name] {
				t.Error("replay entry has no declaration", name)
			}
			delete(declared, name)
		}
	}
	if len(declared) != 0 {
		t.Error("declared functions without replay", declared)
	}
}

func replayNumbers(t *testing.T, text string) []float64 {
	t.Helper()
	if text == "-" {
		return nil
	}
	var values []float64
	for _, word := range strings.Split(text, ",") {
		bits, err := strconv.ParseUint(word, 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		values = append(values, math.Float64frombits(bits))
	}
	return values
}

// Given invalid dimensions and slices together, when both precisions cross the
// C boundary, then validation follows argument order and empty slices are nonnull.
func TestBoundaryErrorOrder(t *testing.T) {
	for _, fs := range []functions{covered["pauli_channel_diamond"]} {
		for _, f := range []any{fs.go64, fs.go32, fs.c64, fs.c32} {
			for _, tc := range []struct {
				n    int
				p, q []float64
				name string
			}{{0, nil, nil, "n"}, {1, nil, nil, "p"}, {1, []float64{1, 0, 0, 0}, nil, "q"}} {
				_, err := call("pauli_channel_diamond", f, fmt.Sprint(tc.n), append(append([]float64{}, tc.p...), tc.q...))
				if errorKind(err) != "InvalidInput:"+tc.name {
					t.Fatalf("want InvalidInput:%s, got %v", tc.name, err)
				}
			}
		}
	}
}

// Given ABI statuses, when translated at the cgo boundary, then InvalidInput and
// NoValue retain Go types and the other classes retain their numeric code/name.
// Reflection constructs the private cgo argument types without a second C shim.
func TestStatusClasses(t *testing.T) {
	fn := reflect.ValueOf(status)
	for _, tc := range []struct {
		code int32
		want string
	}{
		{0, "-"},
		{513, "InvalidInput:p"},
		{2, "NoValue"},
		{515, "null_pointer"},
		{4, "panic"},
		{5, "unknown_error"},
		{127, "unknown"},
	} {
		out := fn.Call([]reflect.Value{
			reflect.ValueOf(tc.code).Convert(fn.Type().In(0)),
			reflect.New(fn.Type().In(1).Elem()),
			reflect.ValueOf("d,p,q"),
		})
		var err error
		if !out[0].IsNil() {
			err = asError(out[0])
		}
		if tc.code&255 <= 2 {
			if tc.code == 0 && err != nil {
				t.Fatal(err)
			}
			if tc.code == 513 {
				var input *diamond.InvalidInputError
				if !errors.As(err, &input) || input.Name != "p" {
					t.Fatalf("status %d: got %v", tc.code, err)
				}
			}
			if tc.code == 513 && !errors.Is(err, diamond.ErrInvalidInput) {
				t.Fatal("InvalidInput sentinel lost")
			}
			if tc.code == 2 && !errors.Is(err, diamond.ErrNoValue) {
				t.Fatal("NoValue sentinel lost")
			}
		} else if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("status %d (%s)", tc.code, tc.want)) {
			t.Fatalf("status %d: got %v, want %s", tc.code, err, tc.want)
		}
	}
}

// Given the pure Go B37 surface, when both generic instantiations compile, then
// every numerical declaration has replay evidence in the module's existing tests.
func TestPureFunctionInventory(t *testing.T) {
	later := map[string][2]any{
		"schatten_norm":                             {diamond.SchattenNorm[float64], diamond.SchattenNorm[float32]},
		"state_fidelity":                            {diamond.StateFidelity[float64], diamond.StateFidelity[float32]},
		"weyl_channel_diamond":                      {diamond.WeylChannelDiamond[float64], diamond.WeylChannelDiamond[float32]},
		"dephasing_diamond":                         {diamond.DephasingDiamond[float64], diamond.DephasingDiamond[float32]},
		"weyl_channel_choi":                         {diamond.WeylChannelChoi[float64], diamond.WeylChannelChoi[float32]},
		"pauli_transfer_matrix":                     {diamond.PauliTransferMatrix[float64], diamond.PauliTransferMatrix[float32]},
		"process_fidelity":                          {diamond.ProcessFidelity[float64], diamond.ProcessFidelity[float32]},
		"unitarity":                                 {diamond.Unitarity[float64], diamond.Unitarity[float32]},
		"unitary_diamond_copies_from_phases":        {diamond.UnitaryDiamondCopiesFromPhases[float64], diamond.UnitaryDiamondCopiesFromPhases[float32]},
		"unitary_discrimination_copies_from_phases": {diamond.UnitaryDiscriminationCopiesFromPhases[float64], diamond.UnitaryDiscriminationCopiesFromPhases[float32]},
		"copies_for_perfect_discrimination":         {diamond.CopiesForPerfectDiscrimination[float64], diamond.CopiesForPerfectDiscrimination[float32]},
		"pauli_channel_discrimination":              {diamond.PauliChannelDiscrimination[float64], diamond.PauliChannelDiscrimination[float32]},
		"depolarizing_discrimination":               {diamond.DepolarizingDiscrimination[float64], diamond.DepolarizingDiscrimination[float32]},
		"qubit_ptm_discrimination":                  {diamond.QubitPtmDiscrimination[float64], diamond.QubitPtmDiscrimination[float32]},
	}
	for name, fs := range covered {
		later[name] = [2]any{fs.go64, fs.go32}
	}
	if len(later) != 37 || diamond.MaxDim != 16 || diamond.Version == "" {
		t.Fatal("B37 inventory or constants changed")
	}
	for name, pair := range later {
		for _, f := range pair {
			if reflect.TypeOf(f).Kind() != reflect.Func {
				t.Error("missing generic function", name)
			}
		}
	}
	// Public NoValue is deterministic here, unlike forcing Jacobi nonconvergence.
	for _, f := range later["copies_for_perfect_discrimination"] {
		fn := reflect.ValueOf(f)
		out := fn.Call([]reflect.Value{convert(reflect.ValueOf([]float64{0, 0}), fn.Type().In(0))})
		err, ok := out[1].Interface().(error)
		var noValue *diamond.NoValueError
		if !ok || !errors.As(err, &noValue) || !errors.Is(err, diamond.ErrNoValue) || noValue.Reason != "no perfect discrimination within u32 copies" {
			t.Fatalf("NoValue class/reason lost: %v", out[1])
		}
	}
}
