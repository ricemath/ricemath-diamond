package diamond

import "testing"

func pauliFunctions[T Float]() map[string]replayFunc[T] {
	return map[string]replayFunc[T]{
		"pauli_diagonal_diamond": func(_ string, i []int, a []T) ([]T, error) { v, e := PauliDiagonalDiamond(i[0], a); return []T{v}, e },
		"pauli_channel_diamond": func(_ string, i []int, a []T) ([]T, error) {
			m := 1
			for k := 0; k < i[0]; k++ {
				m *= 4
			}
			p, q := split(a, m)
			v, e := PauliChannelDiamond(i[0], p, q)
			return []T{v}, e
		},
		"qubit_ptm_diamond": func(_ string, _ []int, a []T) ([]T, error) {
			p, q := split(a, 3)
			v, e := QubitPtmDiamond(p, q)
			return []T{v}, e
		},
		"depolarizing_diamond": func(_ string, i []int, a []T) ([]T, error) {
			v, e := DepolarizingDiamond(i[0], a[0], a[1])
			return []T{v}, e
		},
		"weyl_channel_diamond": func(_ string, i []int, a []T) ([]T, error) {
			p, q := split(a, i[0]*i[0])
			v, e := WeylChannelDiamond(i[0], p, q)
			return []T{v}, e
		},
		"dephasing_diamond": func(_ string, i []int, a []T) ([]T, error) {
			v, e := DephasingDiamond(i[0], a[0], a[1])
			return []T{v}, e
		},
		"weyl_channel_choi": func(v string, i []int, a []T) ([]T, error) {
			d := i[0]
			n := d * d * d * d
			if v == "short" {
				n = 0
			}
			out := zeros[T](n)
			e := WeylChannelChoi(d, a, out)
			return flat(out), e
		},
	}
}
func replayPauli[T Float](t *testing.T) {
	replayNamed(t, replayTable[T](), pauliFunctions[T](), map[string][3]int{"pauli_diagonal_diamond": {10, 4, 6}, "pauli_channel_diamond": {10, 4, 6}, "qubit_ptm_diamond": {10, 2, 8}, "depolarizing_diamond": {12, 4, 8}})
	replayNamed(t, dataTable[T]("weyl"), pauliFunctions[T](), map[string][3]int{"weyl_channel_diamond": {9, 3, 6}, "dephasing_diamond": {7, 1, 6}, "weyl_channel_choi": {14, 8, 6}})
}
func TestPauliDiagonalDiamondPauliChannelDiamondQubitPtmDiamondDepolarizingDiamondDephasingDiamondWeylReplay(t *testing.T) {
	replayPauli[float64](t)
	replayPauli[float32](t)
}
func TestPauliF32AgreesWithF64(t *testing.T) {
	agreeFunctions(t, pauliFunctions[float32](), pauliFunctions[float64](), 28)
}
