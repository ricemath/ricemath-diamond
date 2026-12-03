package diamond

import "testing"

func TestNewDiamondBoundsDistanceBoundsDimensionAndArgumentOrder(t *testing.T) {
	bad := []Complex[float64]{{Re: 0, Im: 1}}
	good := []Complex[float64]{{Re: 1}}
	for _, tc := range []struct {
		in, out int
		j1, j2  []Complex[float64]
		want    string
	}{
		{0, 0, bad, nil, "d_in"},
		{17, 0, bad, nil, "d_in"},
		{1, 0, bad, nil, "d_out"},
		{4, 8, bad, nil, "d_out"},
		{1, 1, bad, nil, "j1"},
		{1, 1, good, bad, "j2"},
	} {
		_, err := DistanceBounds(tc.in, tc.out, tc.j1, tc.j2)
		if !errorMatches("InvalidInput:"+tc.want, err) {
			t.Fatal(err)
		}
	}
}
