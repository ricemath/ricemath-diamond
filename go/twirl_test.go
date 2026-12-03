package diamond

import (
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
