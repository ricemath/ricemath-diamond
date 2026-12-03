package diamond

import (
	"errors"
	"math"
	"testing"
)

// Rust coverage map: hermitian_eigenvalues -> HermitianEigenvalues,
// hermitian_eigen -> HermitianEigen, psd_sqrt -> PsdSqrt.
func eigenFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"hermitian_eigenvalues": func(_ string, i []int, a []T) ([]T, error) {
			v := make([]T, min(i[0], 64))
			err := HermitianEigenvalues(i[0], cm(a), v)
			return v, err
		},
		"hermitian_eigen": func(_ string, i []int, a []T) ([]T, error) {
			d := i[0]
			v := make([]T, min(d, 64))
			q := zeros[T](min(d, 64) * min(d, 64))
			err := HermitianEigen(d, cm(a), v, q)
			return v, err
		},
		"psd_sqrt": replayMatrix(PsdSqrt[T], func(i []int) int { return i[0] * i[0] }),
	}
}

func replayEigen[T Float](t *testing.T) {
	t.Helper()
	counts := map[string][2]int{"hermitian_eigenvalues": {16, 4}, "hermitian_eigen": {16, 4}, "psd_sqrt": {10, 2}}
	for name, f := range eigenFunctions[T]() {
		r := replay(t, name, f)
		if [2]int{r.rows, r.errorRows} != counts[name] {
			t.Errorf("%s: %+v", name, r)
		}
	}
}
func TestHermitianEigenReplayF64(t *testing.T) { replayEigen[float64](t) }
func TestHermitianEigenReplayF32(t *testing.T) { replayEigen[float32](t) }

// Route P: residuals, orthonormality, and trace on all twelve eigenvector value rows.
func eigenVectors[T Float](t *testing.T) {
	t.Helper()
	table := replayTable[T]()
	checked := 0
	for _, r := range table.Rows {
		if r[table.Col("function")] != "hermitian_eigen" || r[table.Col("error")] != "-" {
			continue
		}
		d := ints(r[table.Col("ints")])[0]
		a := cm(args[T](r[table.Col("args")]))
		v, q := make([]T, d), zeros[T](d*d)
		if err := HermitianEigen(d, a, v, q); err != nil {
			t.Fatal(err)
		}
		checkEigenVectors(t, d, a, v, q)
		checked++
	}
	if checked != 12 {
		t.Fatalf("checked %d rows", checked)
	}
}

func checkEigenVectors[T Float](t *testing.T, d int, a []Complex[T], v []T, q []Complex[T]) {
	t.Helper()
	norm := 0.0
	for _, z := range a {
		norm = math.Hypot(norm, float64(z.Abs()))
	}
	tol, trace := 64*float64(d)*eps[T](), 0.0
	floor := math.Float64frombits(0x0010000000000000)
	if is32[T]() {
		floor = float64(math.Float32frombits(0x00800000))
	}
	for k := 0; k < d; k++ {
		trace += float64(v[k]) - float64(a[k*d+k].Re)
		for row := 0; row < d; row++ {
			av := ComplexZero[T]()
			for c := 0; c < d; c++ {
				av = av.Add(a[row*d+c].Mul(q[c*d+k]))
			}
			if float64(av.Sub(q[row*d+k].Scale(v[k])).Abs()) > tol*norm+tol*floor {
				t.Fatal("eigenvector residual")
			}
		}
		for l := 0; l < d; l++ {
			ip := ComplexZero[T]()
			for row := 0; row < d; row++ {
				ip = ip.Add(q[row*d+k].Conj().Mul(q[row*d+l]))
			}
			want := 0.0
			if k == l {
				want = 1
			}
			if math.Abs(float64(ip.Re)-want) > tol || math.Abs(float64(ip.Im)) > tol {
				t.Fatal("orthonormality")
			}
		}
	}
	if math.Abs(trace) > tol*math.Max(norm, 1e-300)*4 {
		t.Fatalf("trace %g", trace)
	}
}
func TestHermitianEigenVectorsF64(t *testing.T) { eigenVectors[float64](t) }
func TestHermitianEigenVectorsF32(t *testing.T) { eigenVectors[float32](t) }

func TestPsdSqrtSquaresBackAndCutoff(t *testing.T) {
	for _, a := range [][]Complex[float64]{
		{{Re: 0.5}, {Re: 0.125, Im: -0.25}, {Re: 0.125, Im: 0.25}, {Re: 0.5}},
		{{Re: 0.5}, {Re: 0.5}, {Re: 0.5}, {Re: 0.5}},
	} {
		s := zeros[float64](5)
		s[4] = ComplexReal(7.0)
		if err := PsdSqrt(2, a, s); err != nil {
			t.Fatal(err)
		}
		for i := 0; i < 2; i++ {
			for j := 0; j < 2; j++ {
				ss := s[i*2].Mul(s[j]).Add(s[i*2+1].Mul(s[2+j]))
				if ss.Sub(a[i*2+j]).Abs() > 1e-15 {
					t.Fatal("square root residual")
				}
			}
		}
		s32 := zeros[float32](4)
		a32 := make([]Complex[float32], 0, len(a))
		for _, z := range a {
			a32 = append(a32, NewComplex(float32(z.Re), float32(z.Im)))
		}
		if err := PsdSqrt(2, a32, s32); err != nil {
			t.Fatal(err)
		}
		for i, z := range s32 {
			if !closeValue(z.Re, float32(s[i].Re), 16) || !closeValue(z.Im, float32(s[i].Im), 16) {
				t.Fatal("f32 root")
			}
		}
		if math.Float64bits(s[4].Re) != math.Float64bits(7) {
			t.Fatal("output tail")
		}
	}
	for _, small := range []float64{-8 * epsilon[float64](), 8 * epsilon[float64]()} {
		out := zeros[float64](4)
		if err := PsdSqrt(2, []Complex[float64]{{Re: 1}, {}, {}, {Re: small}}, out); err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(out[3].Re) != 0 {
			t.Fatal("cutoff")
		}
	}
	out := zeros[float64](4)
	requireInput(t, PsdSqrt(2, []Complex[float64]{{Re: 1}, {}, {}, {Re: -0.0625}}, out), "a")
	if cutoff(2, 1.0) <= 0 || cutoff(2, 0.0) > 0 {
		t.Fatal("cutoff scale")
	}
}

func requireInput(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func TestHermitianEigenInputChecksAndLargestDimension(t *testing.T) {
	a := []Complex[float64]{{Re: 1}, {Re: 1}, {Re: 1}, {Re: 1}}
	v, q := make([]float64, 3), zeros[float64](5)
	for _, d := range []int{-1, 0, 17} {
		requireInput(t, HermitianEigenvalues(d, a, nil), "d")
	}
	requireInput(t, HermitianEigenvalues(2, a, v[:1]), "values")
	requireInput(t, HermitianEigen(2, a, v, q[:3]), "vectors")
	requireInput(t, HermitianEigen(2, a, v[:1], nil), "values")
	requireInput(t, PsdSqrt(2, a, q[:3]), "out")
	for _, bad := range [][]Complex[float64]{nil, {{Re: math.NaN()}, {}, {}, {}}, {{Re: math.Inf(1)}, {}, {}, {}}, {{Im: 1}, {}, {}, {}}, {{}, {Re: 1}, {}, {}}} {
		requireInput(t, HermitianEigenvalues(2, bad, nil), "a")
		requireInput(t, HermitianEigen(2, bad, nil, nil), "a")
		requireInput(t, PsdSqrt(2, bad, nil), "a")
	}
	d := MaxDim
	a = zeros[float64](d * d)
	for k := 0; k < d; k++ {
		a[k*d+k] = ComplexReal(float64(k))
		if k > 0 {
			a[k*d+k-1] = NewComplex(0.5, 0.25)
			a[(k-1)*d+k] = NewComplex(0.5, -0.25)
		}
	}
	v = make([]float64, d+1)
	v[d] = 7
	q = zeros[float64](d*d + 1)
	q[d*d] = ComplexReal(7.0)
	if err := HermitianEigen(d, a, v, q); err != nil {
		t.Fatal(err)
	}
	checkEigenVectors(t, d, a, v[:d], q[:d*d])
	for i := 1; i < d; i++ {
		if v[i-1] > v[i] {
			t.Fatal("order")
		}
	}
	if math.Float64bits(v[d]) != math.Float64bits(7) || math.Float64bits(q[d*d].Re) != math.Float64bits(7) {
		t.Fatal("tails")
	}
}

func TestHermitianEigenTwoByTwoZeroDiagonalOneByOne(t *testing.T) {
	for _, tc := range []struct {
		d    int
		a    []Complex[float64]
		want []float64
	}{
		{2, []Complex[float64]{{Re: 2}, {Im: -1}, {Im: 1}, {Re: 2}}, []float64{1, 3}},
		{3, zeros[float64](9), []float64{0, 0, 0}},
		{2, []Complex[float64]{{Re: 3}, {}, {}, {Re: -1}}, []float64{-1, 3}},
		{1, []Complex[float64]{{Re: -2.5}}, []float64{-2.5}},
	} {
		v, q := make([]float64, tc.d), zeros[float64](tc.d*tc.d)
		if err := HermitianEigen(tc.d, tc.a, v, q); err != nil {
			t.Fatal(err)
		}
		for i, w := range tc.want {
			if !closeValue(v[i], w, 4) {
				t.Fatal(v)
			}
		}
		checkEigenVectors(t, tc.d, tc.a, v, q)
	}
	v := make([]float64, 2)
	work := zeros[float64](4)
	if err := eigenLower(2, []Complex[float64]{{Re: 1}, {Re: 7, Im: 7}, {}, {Re: 2}}, v, nil, work); err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(v[0]) != math.Float64bits(1) || math.Float64bits(v[1]) != math.Float64bits(2) {
		t.Fatal("lower triangle")
	}
}
