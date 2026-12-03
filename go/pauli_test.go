package diamond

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
