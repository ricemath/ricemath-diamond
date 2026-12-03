package diamond

import "testing"

func unitaryReplays[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "unitary_diamond_from_phases", func(_ string, _ []int, a []T) ([]T, error) {
		v, err := UnitaryDiamondFromPhases(a)
		return []T{v}, err
	})
	if r.rows != 26 || r.errorRows != 4 {
		t.Fatalf("phases: %+v", r)
	}
	r = replay(t, "unitary_diamond_qubit", func(_ string, _ []int, a []T) ([]T, error) {
		u, v := split(a, 8)
		d, err := UnitaryDiamondQubit(cm(u), cm(v))
		return []T{d}, err
	})
	if r.rows != 14 || r.errorRows != 3 {
		t.Fatalf("qubit: %+v", r)
	}
}

func TestUnitaryDiamondFromPhasesUnitaryDiamondQubitReplay(t *testing.T) {
	unitaryReplays[float64](t)
	unitaryReplays[float32](t)
}
