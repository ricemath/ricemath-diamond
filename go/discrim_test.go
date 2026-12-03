package diamond

import (
	"math"
	"testing"
)

func discrimEval[T Float](name string, i []int, a []T) (T, error) {
	switch name {
	case "unitary_discrimination_from_phases":
		return UnitaryDiscriminationFromPhases(a[0], a[1:])
	case "unitary_discrimination_qubit":
		u, v := split(a[1:], 8)
		return UnitaryDiscriminationQubit(a[0], cm(u), cm(v))
	case "unitary_diamond_copies_from_phases":
		return UnitaryDiamondCopiesFromPhases(a, copiesCount(i[0]))
	case "unitary_discrimination_copies_from_phases":
		return UnitaryDiscriminationCopiesFromPhases(a[0], a[1:], copiesCount(i[0]))
	case "copies_for_perfect_discrimination":
		n, e := CopiesForPerfectDiscrimination(a)
		return T(n), e
	case "pauli_channel_discrimination":
		p, q := split(a[1:], (len(a)-1)/2)
		return PauliChannelDiscrimination(a[0], i[0], p, q)
	case "depolarizing_discrimination":
		return DepolarizingDiscrimination(a[0], i[0], a[1], a[2])
	default:
		x, y := split(a[1:], 3)
		return QubitPtmDiscrimination(a[0], x, y)
	}
}

func discrimReplay[T Float](t *testing.T) {
 call := func(n, _ string, i []int, a []T) ([]T, error) { return scalarResult(discrimEval(n, i, a)) }
 replayGroup(t, "fixtures/values", map[string]int{"unitary_discrimination_from_phases":13, "unitary_discrimination_qubit":7}, call)
 replayGroup(t, "data/copies", map[string]int{"unitary_diamond_copies_from_phases":14, "unitary_discrimination_copies_from_phases":10, "copies_for_perfect_discrimination":10}, call)
 replayGroup(t, "data/pdiscrim", map[string]int{"pauli_channel_discrimination":4, "depolarizing_discrimination":4, "qubit_ptm_discrimination":4}, call)
}
func TestUnitaryDiscriminationCopiesFromPhasesPauliChannelDiscriminationReplay(t *testing.T) {
 discrimReplay[float64](t)
 discrimReplay[float32](t)
}
func discrimErrors[T Float](t *testing.T) {
	t.Helper()
	id := unitaryDiag(T(0), T(0))
	bad := make([]Complex[T], 4)
	bad[0].Re = T(math.NaN())
	for _, w := range []T{1.5, -1, T(math.NaN()), T(math.Inf(1))} {
		_, e := UnitaryDiscriminationFromPhases(w, nil)
		assertTwirlError(t, e, "prior")
		_, e = UnitaryDiscriminationQubit(w, bad, nil)
		assertTwirlError(t, e, "prior")
	}
	_, e := UnitaryDiscriminationQubit(T(0.5), bad, nil)
	assertTwirlError(t, e, "u")
	_, e = UnitaryDiscriminationQubit(T(0.5), id, bad)
	assertTwirlError(t, e, "v")
	_, e = UnitaryDiscriminationFromPhases(T(0), []T{T(math.NaN())})
	assertTwirlError(t, e, "phases")
	_, e = UnitaryDiscriminationQubit(T(1), id, bad)
	assertTwirlError(t, e, "v")
}

func TestUnitaryDiscriminationFromPhasesErrorsNameFirstArgument(t *testing.T) {
	discrimErrors[float64](t)
	discrimErrors[float32](t)
}

func copiesCount(n int) uint32 {
	if n < 0 || uint64(n) > math.MaxUint32 {
		panic("copy count outside uint32")
	}
	return uint32(n)
}

