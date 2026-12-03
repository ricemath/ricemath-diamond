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

func witnessReplay[T Float](t *testing.T) {
	t.Helper()
	for name, count := range map[string]int{"diamond_lower_at": 27, "diamond_lower_product": 14} {
		r := replay(t, name, func(_ string, i []int, a []T) ([]T, error) { v, e := witnessEval(name, i, a); return []T{v}, e })
		if r.rows != count {
			t.Fatal(name, r)
		}
	}
}

func TestDiamondLowerAtDiamondLowerProductReplay(t *testing.T) {
	witnessReplay[float64](t)
	witnessReplay[float32](t)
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

func witnessProperties[T Float](t *testing.T) {
	t.Helper()
	table := replayTable[T]()
	count := 0
	for _, r := range table.Rows {
		name := r[0]
		if (name != "diamond_lower_at" && name != "diamond_lower_product") || r[table.Col("error")] != "-" {
			continue
		}
		i := ints(r[table.Col("ints")])
		a := args[T](r[table.Col("args")])
		n := i[0] * i[1]
		j := cm(a[:2*n*n])
		norm := must(TraceNorm(n, j))
		y := must(witnessEval(name, i, a))
		if float64(y-norm) > 64*eps[T]()*float64(fmax(norm, T(1))) {
			t.Fatal("witness exceeds Choi norm", y, norm)
		}
		sigma := zeros[T](i[0] * i[0])
		for k := 0; k < i[0]; k++ {
			sigma[k*i[0]+k] = ComplexReal(T(1) / T(i[0]))
		}
		if !closeValue(must(DiamondLowerAt(i[0], i[1], j, sigma)), norm/T(i[0]), 64) {
			t.Fatal("mixed reference")
		}
		count++
	}
	if count != 33 {
		t.Fatal(count)
	}
}

func witnessPureStates[T Float](t *testing.T) {
	t.Helper()
	j := zeros[T](16)
	for i := 0; i < 4; i++ {
		for k := 0; k <= i; k++ {
			im := T(0.25)
			if i == k {
				im = 0
			}
			z := NewComplex(T(i+k+1), im)
			j[i*4+k] = z
			j[k*4+i] = z.Conj()
		}
	}
	for _, psi := range [][]Complex[T]{{ComplexOne[T](), ComplexZero[T]()}, {NewComplex(T(0.5), T(0.5)), NewComplex(T(0.5), T(-0.5))}, {ComplexReal(T(0.6)), NewComplex(T(0), T(0.8))}} {
		sigma := zeros[T](4)
		ket := zeros[T](2)
		for i, x := range psi {
			ket[i] = x.Conj()
			for k, y := range psi {
				sigma[i*2+k] = x.Mul(y.Conj())
			}
		}
		if !closeValue(must(DiamondLowerAt(2, 2, j, sigma)), must(DiamondLowerProduct(2, 2, j, ket)), 64) {
			t.Fatal("pure state")
		}
	}
	for _, diag := range [][2]T{{1, 1}, {1.25, -0.25}} {
		sigma := []Complex[T]{ComplexReal(diag[0]), ComplexZero[T](), ComplexZero[T](), ComplexReal(diag[1])}
		_, err := DiamondLowerAt(2, 2, j, sigma)
		assertTwirlError(t, err, "sigma")
	}
}

func TestDiamondLowerAtDiamondLowerProductProperties(t *testing.T) {
	witnessProperties[float64](t)
	witnessProperties[float32](t)
	witnessPureStates[float64](t)
	witnessPureStates[float32](t)
}

func TestDiamondLowerAtUnitaryDiscriminationF32AgreesWithF64(t *testing.T) {
	table := replayTable[float32]()
	counts := map[string]int{}
	for _, r := range table.Rows {
		name := r[0]
		if r[table.Col("error")] != "-" {
			continue
		}
		i := ints(r[table.Col("ints")])
		a32 := args[float32](r[table.Col("args")])
		a64 := args[float64](r[table.Col("args")])
		var x, y, bound float64
		switch name {
		case "diamond_lower_at", "diamond_lower_product":
			x = float64(must(witnessEval(name, i, a32)))
			y = must(witnessEval(name, i, a64))
			bound = 128 * eps[float32]() * num(r[table.Col("scale")])
		case "unitary_discrimination_from_phases", "unitary_discrimination_qubit":
			x = float64(must(discrimEval(name, i, a32)))
			y = must(discrimEval(name, i, a64))
			bound = 64 * eps[float32]()
		default:
			continue
		}
		if !within(abs(x-y), bound) {
			t.Fatal(name, x, y)
		}
		counts[name]++
	}
	if counts["diamond_lower_at"]+counts["diamond_lower_product"] != 33 || counts["unitary_discrimination_from_phases"]+counts["unitary_discrimination_qubit"] != 15 {
		t.Fatal(counts)
	}
}
