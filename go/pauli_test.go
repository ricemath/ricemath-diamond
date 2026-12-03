package diamond

import "testing"

func resultError[T any](_ T, err error) error { return err }
func replayPauli[T Float](name, variant string, i []int, a []T) ([]T, error) {
	d := get(i, 0)
	switch name {
	case "pauli_diagonal_diamond":
		return scalarResult(PauliDiagonalDiamond(d, a))
	case "pauli_channel_diamond":
		p, q := split(a, 1<<(2*min(d, 4)))
		return scalarResult(PauliChannelDiamond(d, p, q))
	case "qubit_ptm_diamond":
		p, q := split(a, 3)
		return scalarResult(QubitPtmDiamond(p, q))
	case "depolarizing_diamond":
		return scalarResult(DepolarizingDiamond(d, a[0], a[1]))
	case "dephasing_diamond":
		return scalarResult(DephasingDiamond(d, a[0], a[1]))
	case "weyl_channel_diamond":
		p, q := split(a, d*d)
		return scalarResult(WeylChannelDiamond(d, p, q))
	default:
		n := d * d * d * d
		if variant == "short" {
			n = 0
		}
		out := zeros[T](n)
		err := WeylChannelChoi(d, a, out)
		return flat(out), err
	}
}

func pauliReplay[T Float](t *testing.T) {
	replayGroup(t, "fixtures/values", map[string]int{"pauli_diagonal_diamond": 10, "pauli_channel_diamond": 10, "qubit_ptm_diamond": 10, "depolarizing_diamond": 12}, replayPauli[T])
	replayGroup(t, "data/weyl", map[string]int{"weyl_channel_diamond": 10, "dephasing_diamond": 10, "weyl_channel_choi": 10}, replayPauli[T])
}

func TestPauliDiagonalDiamondPauliChannelDiamondQubitPtmDiamondDepolarizingDiamondDephasingDiamondWeylReplay(t *testing.T) {
	pauliReplay[float32](t)
	pauliReplay[float64](t)
}
