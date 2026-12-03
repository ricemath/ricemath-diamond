package diamond

import (
	"math"
	"testing"
)

func discrimEval[T Float](name string, i []int, a []T) (T, error) {
	switch name {
	case "diamond_lower_at", "diamond_lower_product":
		j, state := split(a, 2*i[0]*i[1]*i[0]*i[1])
		if name == "diamond_lower_at" {
			return DiamondLowerAt(i[0], i[1], cm(j), cm(state))
		}
		return DiamondLowerProduct(i[0], i[1], cm(j), cm(state))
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
	replayGroup(t, "fixtures/values", map[string]int{"unitary_discrimination_from_phases": 13, "unitary_discrimination_qubit": 7, "diamond_lower_at": 27, "diamond_lower_product": 14}, call)
	replayGroup(t, "data/copies", map[string]int{"unitary_diamond_copies_from_phases": 23, "unitary_discrimination_copies_from_phases": 6, "copies_for_perfect_discrimination": 5}, call)
	replayGroup(t, "data/pdiscrim", map[string]int{"pauli_channel_discrimination": 7, "depolarizing_discrimination": 3, "qubit_ptm_discrimination": 2}, call)
}

func TestUnitaryDiscriminationCopiesFromPhasesPauliChannelDiscriminationDiamondLowerAtDiamondLowerProductReplay(t *testing.T) {
	discrimReplay[float64](t)
	discrimReplay[float32](t)
}

func copiesCount(n int) uint32 {
	if n < 0 || uint64(n) > math.MaxUint32 {
		panic("copy count outside uint32")
	}
	return uint32(n)
}
