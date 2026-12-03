package diamond

import (
	"math"
	"testing"
)

// Rust coverage map: hermitian_eigenvalues -> HermitianEigenvalues,
// hermitian_eigen -> HermitianEigen, psd_sqrt -> PsdSqrt;
// diamond_bounds -> NewDiamondBounds, diamond_distance_bounds -> DistanceBounds.
func replayEigenAndBounds[T Float](t *testing.T) {
	t.Helper()
	for name, want := range map[string][2]int{
		"hermitian_eigenvalues": {16, 4}, "hermitian_eigen": {16, 4},
		"psd_sqrt": {10, 2}, "diamond_bounds": {19, 4}, "diamond_distance_bounds": {16, 5},
	} {
		r := replay(t, name, func(_ string, i []int, a []T) ([]T, error) {
			d := i[0]
			v, q := make([]T, min(d, MaxDim)), zeros[T](min(d, MaxDim)*min(d, MaxDim))
			switch name {
			case "hermitian_eigenvalues":
				return v, HermitianEigenvalues(d, cm(a), v)
			case "hermitian_eigen":
				return v, HermitianEigen(d, cm(a), v, q)
			case "psd_sqrt":
				err := PsdSqrt(d, cm(a), q)
				return flat(q), err
			default:
				var b Bounds[T]
				var err error
				if name == "diamond_bounds" {
					b, err = NewDiamondBounds(d, i[1], cm(a))
				} else {
					x, y := split(a, 2*d*d*i[1]*i[1])
					b, err = DistanceBounds(d, i[1], cm(x), cm(y))
				}
				if err == nil && b.Lower > b.Upper {
					t.Fatal("unordered bounds")
				}
				return []T{b.Lower, b.Upper}, err
			}
		})
		if [2]int{r.rows, r.errorRows} != want {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}

func TestHermitianEigenPsdSqrtNewDiamondBoundsDistanceBoundsReplayF64(t *testing.T) {
	replayEigenAndBounds[float64](t)
}

func TestHermitianEigenPsdSqrtNewDiamondBoundsDistanceBoundsReplayF32(t *testing.T) {
	replayEigenAndBounds[float32](t)
}

func TestHermitianEigenInputChecks(t *testing.T) {
	a := []Complex[float64]{{Re: 1}, {Re: 1}, {Re: 1}, {Re: 1}}
	v, q := make([]float64, 2), zeros[float64](4)
	for _, tc := range []struct {
		err  error
		name string
	}{
		{HermitianEigenvalues(-1, a, nil), "d"},
		{HermitianEigenvalues(0, a, nil), "d"},
		{HermitianEigenvalues(MaxDim+1, a, nil), "d"},
		{HermitianEigenvalues(2, a, v[:1]), "values"},
		{HermitianEigen(2, a, v, q[:3]), "vectors"},
		{HermitianEigen(2, a, v[:1], nil), "values"},
		{PsdSqrt(2, a, q[:3]), "out"},
	} {
		if !errorMatches("InvalidInput:"+tc.name, tc.err) {
			t.Fatalf("%s: %v", tc.name, tc.err)
		}
	}
	for _, bad := range [][]Complex[float64]{nil, {{Re: math.NaN()}, {}, {}, {}}, {{Re: math.Inf(1)}, {}, {}, {}}, {{Im: 1}, {}, {}, {}}, {{}, {Re: 1}, {}, {}}} {
		for _, err := range []error{HermitianEigenvalues(2, bad, nil), HermitianEigen(2, bad, nil, nil), PsdSqrt(2, bad, nil)} {
			if !errorMatches("InvalidInput:a", err) {
				t.Fatal(err)
			}
		}
	}
}
