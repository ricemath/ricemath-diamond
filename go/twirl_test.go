package diamond

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func twirlReplay[T Float](function string) replayFunc[T] {
	return func(_ string, i []int, a []T) ([]T, error) {
		n, j := i[0], cm(a)
		switch function {
		case "pauli_twirl":
			out := make([]T, 16)
			err := PauliTwirl(n, j, out)
			if err != nil {
				return nil, err
			}
			return out[:1<<(2*n)], nil
		case "pauli_transfer_matrix":
			out := make([]T, 256)
			err := PauliTransferMatrix(n, j, out)
			if err != nil {
				return nil, err
			}
			return out[:1<<(4*n)], nil
		case "average_gate_fidelity":
			v, err := AverageGateFidelity(n, j)
			return []T{v}, err
		case "process_fidelity":
			v, err := ProcessFidelity(n, j)
			return []T{v}, err
		default:
			v, err := Unitarity(n, j)
			return []T{v}, err
		}
	}
}

func ptmTable[T Float]() *fixture.Table {
	file := "ptm.tsv"
	if is32[T]() {
		file = "ptm_f32.tsv"
	}
	return must(fixture.Read("../tests/data/" + file))
}

func twirlReplays[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"pauli_twirl", 11, 4}, {"average_gate_fidelity", 10, 3},
	} {
		r := replay(t, c.name, twirlReplay[T](c.name))
		if r.rows != c.rows || r.errorRows != c.errors {
			t.Fatalf("%s: %+v", c.name, r)
		}
	}
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"pauli_transfer_matrix", 17, 5}, {"process_fidelity", 12, 4}, {"unitarity", 17, 5},
	} {
		r, failures := replayRows(ptmTable[T](), c.name, twirlReplay[T](c.name))
		t.Logf("%s %T: %+v", c.name, T(0), r)
		if len(failures) > 0 {
			t.Error(failureMessage(failures))
		}
		if r.rows != c.rows || r.errorRows != c.errors {
			t.Fatalf("%s: %+v", c.name, r)
		}
	}
}

func TestPauliTwirlAverageGateFidelityPauliTransferMatrixProcessFidelityUnitarityReplay(t *testing.T) {
	twirlReplays[float64](t)
	twirlReplays[float32](t)
}

func assertTwirlClose[T Float](t *testing.T, got, want T, k float64) {
	t.Helper()
	if !closeValue(got, want, k) {
		t.Fatalf("got %v, want %v (%g eps)", got, want, k)
	}
}

func assertTwirlError(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func eachTwirlValue[T Float](table *fixture.Table, function, family string, body func(int, []T)) int {
	count := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != function || r[table.Col("error")] != "-" {
			continue
		}
		if family != "" && r[table.Col("case")] != family {
			continue
		}
		body(ints(r[table.Col("ints")])[0], args[T](r[table.Col("args")]))
		count++
	}
	return count
}

func ptmProperties[T Float](t *testing.T) {
	t.Helper()
	slack := 64.0
	if !is32[T]() {
		slack *= 536870912
	}
	counts := map[string]int{}
	table := ptmTable[T]()
	for _, r := range table.Rows {
		if r[table.Col("function")] != "pauli_transfer_matrix" || r[table.Col("error")] != "-" {
			continue
		}
		family := r[table.Col("case")]
		n := ints(r[table.Col("ints")])[0]
		j := cm(args[T](r[table.Col("args")]))
		dim := 1 << (2 * n)
		out := make([]T, dim*dim+1)
		out[len(out)-1] = 19
		if err := PauliTransferMatrix(n, j, out); err != nil {
			t.Fatal(err)
		}
		assertTwirlClose(t, out[len(out)-1], T(19), 0)
		counts[family]++
		if family == "identity" || family == "unitary" {
			ptmOrthogonal(t, out, dim, family, slack)
			assertTwirlClose(t, must(Unitarity(n, j)), T(1), slack)
		}
		if family == "depolarizing" {
			assertTwirlClose(t, must(Unitarity(n, j)), T(0.25), slack)
		}
		ptmFidelity(t, n, j, out)
		if n == 1 {
			x, y, z := out[5], out[10], out[15]
			want := []T{(1 + x + y + z) / 4, (1 + x - y - z) / 4, (1 - x + y - z) / 4, (1 - x - y + z) / 4}
			p := make([]T, 4)
			if err := PauliTwirl(n, j, p); err != nil {
				t.Fatal(err)
			}
			for k, v := range p {
				assertTwirlClose(t, v, want[k], slack)
			}
		}
	}
	if counts["identity"] != 2 || counts["unitary"] != 2 || counts["depolarizing"] != 2 {
		t.Fatal(counts)
	}
}

func ptmOrthogonal[T Float](t *testing.T, r []T, dim int, family string, slack float64) {
	t.Helper()
	for p := 0; p < dim; p++ {
		for q := 0; q < dim; q++ {
			want := T(0)
			if p == q {
				want = 1
			}
			if family == "identity" {
				assertTwirlClose(t, r[p*dim+q], want, 32)
			}
			dot := T(0)
			for k := 0; k < dim; k++ {
				dot = T(r[p*dim+k]*r[q*dim+k]) + dot
			}
			assertTwirlClose(t, dot, want, slack)
		}
	}
}

func ptmFidelity[T Float](t *testing.T, n int, j []Complex[T], r []T) {
	t.Helper()
	d, dim := 1<<n, 1<<(2*n)
	trace := T(0)
	for p := 0; p < dim; p++ {
		trace += r[p*dim+p]
	}
	f := must(ProcessFidelity(d, j))
	assertTwirlClose(t, f, trace/T(dim), 64)
	assertTwirlClose(t, must(AverageGateFidelity(d, j)), (T(T(d)*f)+1)/T(d+1), 64)
}

func twirlProperties[T Float](t *testing.T) {
	t.Helper()
	count := eachTwirlValue[T](replayTable[T](), "pauli_twirl", "", func(n int, a []T) {
		d, dim := 1<<n, 1<<(2*n)
		j := cm(a)
		out := make([]T, dim+1)
		out[dim] = 23
		if err := PauliTwirl(n, j, out); err != nil {
			t.Fatal(err)
		}
		mass, sum := T(0), T(0)
		for k := 0; k < dim; k++ {
			mass += j[k*dim+k].Re
			sum += out[k]
		}
		mass /= T(d)
		assertTwirlClose(t, sum, mass, 16)
		assertTwirlClose(t, out[dim], T(23), 0)
		if n == 1 {
			assertTwirlClose(t, must(AverageGateFidelity(d, j)), (T(2*out[0])+1)/3, 8)
		}
		if mass <= 0 {
			t.Fatalf("nonpositive trace: %v", mass)
		}
		for k := range j {
			j[k] = j[k].Scale(1 / mass)
		}
		if err := PauliTwirl(n, j, out); err != nil {
			t.Fatal(err)
		}
		sum = 0
		for _, v := range out[:dim] {
			sum += v
		}
		assertTwirlClose(t, sum, T(1), 16)
	})
	if count != 7 {
		t.Fatal(count)
	}
	for d := 1; d <= 4; d++ {
		j := zeros[T](d * d * d * d)
		for i := 0; i < d; i++ {
			for k := 0; k < d; k++ {
				j[(i*d+i)*d*d+k*d+k] = ComplexOne[T]()
			}
		}
		assertTwirlClose(t, must(AverageGateFidelity(d, j)), T(1), 8)
	}
	pauliChannelTwirl[T](t)
}

func pauliChannelTwirl[T Float](t *testing.T) {
	t.Helper()
	z, o, im := ComplexZero[T](), ComplexOne[T](), NewComplex(T(0), T(1))
	paulis := [][]Complex[T]{{o, z, z, o}, {z, o, o, z}, {z, im.Neg(), im, z}, {o, z, z, o.Neg()}}
	probs := []T{0.5, 0.25, 0.125, 0.125}
	j := zeros[T](16)
	for m, p := range probs {
		v := []Complex[T]{paulis[m][0], paulis[m][2], paulis[m][1], paulis[m][3]}
		for x := 0; x < 4; x++ {
			for y := 0; y < 4; y++ {
				j[x*4+y] = j[x*4+y].Add(v[x].Mul(v[y].Conj()).Scale(p))
			}
		}
	}
	out := make([]T, 4)
	if err := PauliTwirl(1, j, out); err != nil {
		t.Fatal(err)
	}
	for k, v := range out {
		assertTwirlClose(t, v, probs[k], 8)
	}
}

func TestPauliTwirlAverageGateFidelityPauliTransferMatrixProcessFidelityUnitarityProperties(t *testing.T) {
	twirlProperties[float64](t)
	twirlProperties[float32](t)
	ptmProperties[float64](t)
	ptmProperties[float32](t)
	// Include every unitarity value row in the independent fidelity relation.
	for _, t32 := range []bool{false, true} {
		if t32 {
			ptmUnitarityFidelity[float32](t)
		} else {
			ptmUnitarityFidelity[float64](t)
		}
	}
}

func ptmUnitarityFidelity[T Float](t *testing.T) {
	t.Helper()
	count := eachTwirlValue[T](ptmTable[T](), "unitarity", "", func(n int, a []T) {
		r := make([]T, 1<<(4*n))
		j := cm(a)
		if err := PauliTransferMatrix(n, j, r); err != nil {
			t.Fatal(err)
		}
		ptmFidelity(t, n, j, r)
	})
	if count != 12 {
		t.Fatal(count)
	}
}

func TestPauliTwirlPauliTransferMatrixValidation(t *testing.T) {
	for _, n := range []int{1, 2} {
		j := zeros[float64](1 << (4 * n))
		for _, length := range []int{0, (1 << (2 * n)) - 1} {
			assertTwirlError(t, PauliTwirl(n, j, make([]float64, length)), "out")
		}
		assertTwirlError(t, PauliTransferMatrix(n, j, make([]float64, len(j)-1)), "out")
	}
	for _, n := range []int{-1, 0, 3, math.MaxInt} {
		assertTwirlError(t, PauliTwirl[float64](n, nil, nil), "n")
	}
	bad := zeros[float64](16)
	bad[0].Re = math.NaN()
	assertTwirlError(t, PauliTwirl(1, bad, nil), "j")
	bad[0] = ComplexZero[float64]()
	bad[1] = ComplexOne[float64]()
	assertTwirlError(t, PauliTwirl(1, bad, nil), "j")
	assertTwirlError(t, PauliTwirl[float64](1, nil, nil), "j")
}

func TestPauliTwirlAverageGateFidelityFloatAgreement(t *testing.T) {
	for _, fn := range []string{"pauli_twirl", "average_gate_fidelity"} {
		count := eachTwirlValue[float64](replayTable[float64](), fn, "", func(n int, a []float64) {
			a32 := make([]float32, len(a))
			for k, v := range a {
				a32[k] = float32(v)
			}
			y64 := must(twirlReplay[float64](fn)("", []int{n}, a))
			y32 := must(twirlReplay[float32](fn)("", []int{n}, a32))
			for k, v := range y32 {
				if math.Abs(float64(v)-y64[k]) > 64*eps[float32]()*math.Max(1, math.Abs(y64[k])) {
					t.Fatal(fn, k, v, y64[k])
				}
			}
		})
		if count != 7 {
			t.Fatal(fn, count)
		}
	}
}

func twirlLowerTriangle[T Float](t *testing.T) {
	t.Helper()
	j := zeros[T](16)
	for k := 0; k < 4; k++ {
		j[k*4+k] = ComplexReal(T(1))
	}
	j[4] = NewComplex(T(0.25), T(0.125))
	j[1] = j[4].Conj()
	baseline := make([]T, 16)
	if err := PauliTransferMatrix(1, j, baseline); err != nil {
		t.Fatal(err)
	}
	probs := make([]T, 4)
	if err := PauliTwirl(1, j, probs); err != nil {
		t.Fatal(err)
	}
	fidelity := must(ProcessFidelity(2, j))
	// Accepted upper-triangle and imaginary-diagonal noise must never enter arithmetic.
	j[1].Re += epsilon[T]()
	j[0].Im = epsilon[T]()
	out := make([]T, 16)
	if err := PauliTransferMatrix(1, j, out); err != nil {
		t.Fatal(err)
	}
	for k, v := range out {
		assertTwirlClose(t, v, baseline[k], 0)
	}
	p := make([]T, 4)
	if err := PauliTwirl(1, j, p); err != nil {
		t.Fatal(err)
	}
	for k, v := range p {
		assertTwirlClose(t, v, probs[k], 0)
	}
	assertTwirlClose(t, must(ProcessFidelity(2, j)), fidelity, 0)
}

func TestPauliTwirlPauliTransferMatrixProcessFidelityLowerTriangle(t *testing.T) {
	twirlLowerTriangle[float64](t)
	twirlLowerTriangle[float32](t)
}
