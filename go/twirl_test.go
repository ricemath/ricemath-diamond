package diamond

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
)

func twirlReplay[T Float](function string) replayFunc[T] {
	return func(_ string, i []int, a []T) ([]T, error) {
		n, j := get(i, 0), cm(a)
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
		case "unitarity":
			v, err := Unitarity(n, j)
			return []T{v}, err
		case "unitary_diamond_from_phases":
			v, err := UnitaryDiamondFromPhases(a)
			return []T{v}, err
		default:
			u, v := split(a, 8)
			d, err := UnitaryDiamondQubit(cm(u), cm(v))
			return []T{d}, err
		}
	}
}

func twirlReplays[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name, file   string
		rows, errors int
	}{
		{"pauli_twirl", "values", 11, 4},
		{"average_gate_fidelity", "values", 10, 3},
		{"unitary_diamond_from_phases", "values", 26, 4},
		{"unitary_diamond_qubit", "values", 14, 3},
		{"pauli_transfer_matrix", "ptm", 17, 5},
		{"process_fidelity", "ptm", 12, 4},
		{"unitarity", "ptm", 17, 5},
	} {
		table := replayTable[T]()
		if c.file == "ptm" {
			file := "ptm.tsv"
			if is32[T]() {
				file = "ptm_f32.tsv"
			}
			table = must(fixture.Read("../tests/data/" + file))
		}
		r, failures := replayRows(table, c.name, twirlReplay[T](c.name))
		t.Logf("%s %T: %+v", c.name, T(0), r)
		if len(failures) > 0 {
			t.Error(failureMessage(failures))
		}
		if r.rows != c.rows || r.errorRows != c.errors {
			t.Fatalf("%s: %+v", c.name, r)
		}
	}
}

func TestPauliTwirlAverageGateFidelityPauliTransferMatrixProcessFidelityUnitarityUnitaryDiamondFromPhasesUnitaryDiamondQubitReplay(t *testing.T) {
	twirlReplays[float64](t)
	twirlReplays[float32](t)
}

func assertTwirlClose[T Float](t *testing.T, got, want T, k float64) {
	t.Helper()
	if !closeValue(got, want, k) {
		t.Fatalf("got %v, want %v (%g eps)", got, want, k)
	}
}

func assertTwirlError(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func TestPauliTwirlPauliTransferMatrixValidation(t *testing.T) {
	for _, n := range []int{1, 2} {
		j := zeros[float64](1 << (4 * n))
		for _, length := range []int{0, (1 << (2 * n)) - 1} {
			assertTwirlError(t, PauliTwirl(n, j, make([]float64, length)), "out")
		}
		assertTwirlError(t, PauliTransferMatrix(n, j, make([]float64, len(j)-1)), "out")
	}
	for _, n := range []int{-1, 0, 3, math.MaxInt} {
		assertTwirlError(t, PauliTwirl[float64](n, nil, nil), "n")
	}
	bad := zeros[float64](16)
	bad[0].Re = math.NaN()
	assertTwirlError(t, PauliTwirl(1, bad, nil), "j")
	bad[0] = ComplexZero[float64]()
	bad[1] = ComplexOne[float64]()
	assertTwirlError(t, PauliTwirl(1, bad, nil), "j")
	assertTwirlError(t, PauliTwirl[float64](1, nil, nil), "j")
}
