package diamond

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func witnessEval[T Float](name string, i []int, a []T) (T, error) {
	j, s := split(a, 2*i[0]*i[1]*i[0]*i[1])
	if name == "diamond_lower_at" {
		return DiamondLowerAt(i[0], i[1], cm(j), cm(s))
	}
	return DiamondLowerProduct(i[0], i[1], cm(j), cm(s))
}

func TestDiamondLowerAtDiamondLowerProductReplay(t *testing.T) {
	call64 := func(n, _ string, i []int, a []float64) ([]float64, error) { return scalarResult(witnessEval(n, i, a)) }
	call32 := func(n, _ string, i []int, a []float32) ([]float32, error) { return scalarResult(witnessEval(n, i, a)) }
	counts := map[string]int{"diamond_lower_at": 27, "diamond_lower_product": 14}
	replayGroup(t, "fixtures/values", counts, call64)
	replayGroup(t, "fixtures/values", counts, call32)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"diamond_bounds": NewDiamondBounds[float64], "diamond_distance_bounds": DistanceBounds[float64],
		"choi_from_kraus": ChoiFromKraus[float64], "choi_of_unitary": ChoiOfUnitary[float64], "choi_output_trace": ChoiOutputTrace[float64],
		"hermitian_eigenvalues": HermitianEigenvalues[float64], "hermitian_eigen": HermitianEigen[float64], "psd_sqrt": PsdSqrt[float64],
		"trace_norm": TraceNorm[float64], "operator_norm": OperatorNorm[float64], "helstrom_success": HelstromSuccess[float64], "schatten_norm": SchattenNorm[float64], "state_fidelity": StateFidelity[float64],
		"pauli_diagonal_diamond": PauliDiagonalDiamond[float64], "pauli_channel_diamond": PauliChannelDiamond[float64], "qubit_ptm_diamond": QubitPtmDiamond[float64], "depolarizing_diamond": DepolarizingDiamond[float64], "weyl_channel_diamond": WeylChannelDiamond[float64], "dephasing_diamond": DephasingDiamond[float64], "weyl_channel_choi": WeylChannelChoi[float64],
		"pauli_twirl": PauliTwirl[float64], "average_gate_fidelity": AverageGateFidelity[float64], "pauli_transfer_matrix": PauliTransferMatrix[float64], "process_fidelity": ProcessFidelity[float64], "unitarity": Unitarity[float64],
		"unitary_diamond_from_phases": UnitaryDiamondFromPhases[float64], "unitary_diamond_qubit": UnitaryDiamondQubit[float64],
		"unitary_discrimination_from_phases": UnitaryDiscriminationFromPhases[float64], "unitary_discrimination_qubit": UnitaryDiscriminationQubit[float64], "unitary_diamond_copies_from_phases": UnitaryDiamondCopiesFromPhases[float64], "unitary_discrimination_copies_from_phases": UnitaryDiscriminationCopiesFromPhases[float64], "copies_for_perfect_discrimination": CopiesForPerfectDiscrimination[float64],
		"pauli_channel_discrimination": PauliChannelDiscrimination[float64], "depolarizing_discrimination": DepolarizingDiscrimination[float64], "qubit_ptm_discrimination": QubitPtmDiscrimination[float64], "diamond_lower_at": DiamondLowerAt[float64], "diamond_lower_product": DiamondLowerProduct[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"bounds", "choi", "discrim", "eigen", "norms", "pauli", "twirl", "unitary", "witness"} {
		data := must(os.ReadFile(filepath.Clean("../src/" + module + ".rs")))
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			names[m[1]] = true
			if ports[m[1]] == nil {
				t.Error("missing Go port", m[1])
			}
		}
	}
	for name := range ports {
		if !names[name] {
			t.Error("extra Go port", name)
		}
	}
	if len(names) != 37 || len(ports) != 37 {
		t.Fatal(len(names), len(ports))
	}
}
