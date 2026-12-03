package diamond

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-diamond-rust/go/internal/fixture"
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
	t.Helper()
	for name, count := range map[string]int{"unitary_discrimination_from_phases": 13, "unitary_discrimination_qubit": 7} {
		r := replay(t, name, func(_ string, i []int, a []T) ([]T, error) { v, e := discrimEval(name, i, a); return []T{v}, e })
		if r.rows != count {
			t.Fatal(name, r)
		}
	}
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	for file, want := range map[string]int{"copies": 34, "pdiscrim": 12} {
		table := must(fixture.Read("../tests/data/" + file + suffix))
		total := 0
		for _, name := range []string{"unitary_diamond_copies_from_phases", "unitary_discrimination_copies_from_phases", "copies_for_perfect_discrimination", "pauli_channel_discrimination", "depolarizing_discrimination", "qubit_ptm_discrimination"} {
			found := false
			for _, r := range table.Rows {
				if r[0] == name {
					found = true
					break
				}
			}
			if !found {
				continue
			}
			r, failures := replayRows(table, name, func(_ string, i []int, a []T) ([]T, error) { v, e := discrimEval(name, i, a); return []T{v}, e })
			if len(failures) > 0 {
				t.Error(failureMessage(failures))
			}
			t.Logf("%s %T: %+v", name, T(0), r)
			total += r.rows
		}
		if total != want {
			t.Fatal(file, total)
		}
	}
}

func TestUnitaryDiscriminationCopiesFromPhasesPauliChannelDiscriminationReplay(t *testing.T) {
	discrimReplay[float64](t)
	discrimReplay[float32](t)
}

func discrimProperties[T Float](t *testing.T) {
	t.Helper()
	id := unitaryDiag(T(0), T(0))
	for _, p := range [][]T{{0, 0.25}, {-1, 1.5}, {0, 2.1, 4.2}} {
		d := must(UnitaryDiamondFromPhases(p))
		y := must(UnitaryDiscriminationFromPhases(T(0.5), p))
		if !closeValue(y, (1+d*T(0.5))*T(0.5), 8) {
			t.Fatal(y, d)
		}
		for _, w := range []T{0, 1} {
			if !closeValue(must(UnitaryDiscriminationFromPhases(w, p)), T(1), 0) || !closeValue(must(UnitaryDiscriminationQubit(w, id, unitaryDiag(p[0], p[1]))), T(1), 0) {
				t.Fatal("endpoint")
			}
		}
	}
	for _, p := range [][2]T{{0, 0.5}, {0.25, 2}, {-1, 1.5}, {0, 3}} {
		for _, w := range []T{0, 0.125, 0.5, 0.75, 1} {
			x := must(UnitaryDiscriminationQubit(w, id, unitaryDiag(p[0], p[1])))
			y := must(UnitaryDiscriminationFromPhases(w, p[:]))
			if !closeValue(x, y, 16) {
				t.Fatal(x, y)
			}
		}
	}
	for _, power := range []int{28, 30} {
		a := T(math.Ldexp(1, -power))
		n := must(CopiesForPerfectDiscrimination([]T{0, a}))
		if T(n)*a < T(math.Pi) || T(n-1)*a >= T(math.Pi) {
			t.Fatal("minimal copies", n)
		}
	}
	table := replayTable[T]()
	count := 0
	for _, r := range table.Rows {
		name := r[0]
		if (name != "unitary_discrimination_from_phases" && name != "unitary_discrimination_qubit") || r[table.Col("error")] != "-" {
			continue
		}
		a := args[T](r[table.Col("args")])
		y := must(discrimEval(name, nil, a))
		if y < fmax(a[0], 1-a[0])-T(4)*epsilon[T]() || y > 1+T(4)*epsilon[T]() {
			t.Fatal("probability", y)
		}
		count++
	}
	if count != 15 {
		t.Fatal(count)
	}
}

func TestUnitaryDiscriminationFromPhasesProperties(t *testing.T) {
	discrimProperties[float64](t)
	discrimProperties[float32](t)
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

func pauliDiscrimProperties[T Float](t *testing.T) {
	t.Helper()
	for _, w := range []T{0, 0.25, 0.5, 1} {
		p := []T{0.625, 0.125, 0.125, 0.125}
		q := []T{0.8125, 0.0625, 0.0625, 0.0625}
		y := must(PauliChannelDiscrimination(w, 1, p, q))
		if !closeValue(must(DepolarizingDiscrimination(w, 2, T(0.5), T(0.25))), y, 16) || !closeValue(must(QubitPtmDiscrimination(w, []T{0.5, 0.5, 0.5}, []T{0.75, 0.75, 0.75})), y, 16) {
			t.Fatal("depolarizing forms")
		}
		a, b := []T{0.5, 0.25, 0}, []T{0, 0.5, 0.5}
		pa, pb := discrimProbs(a), discrimProbs(b)
		if !closeValue(must(QubitPtmDiscrimination(w, a, b)), must(PauliChannelDiscrimination(w, 1, pa[:], pb[:])), 16) {
			t.Fatal("PTM forms")
		}
	}
}

func copiesProperties[T Float](t *testing.T) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/copies" + suffix))
	for _, r := range table.Rows {
		if r[table.Col("error")] != "-" {
			continue
		}
		a := args[T](r[table.Col("args")])
		i := ints(r[table.Col("ints")])
		switch r[0] {
		case "copies_for_perfect_discrimination":
			n := must(CopiesForPerfectDiscrimination(a))
			if float64(n) != nums(r[table.Col("o")])[0] {
				t.Fatal("exact count", n)
			}
			if !closeValue(must(UnitaryDiamondCopiesFromPhases(a, n)), T(2), 0) {
				t.Fatal("certainty")
			}
			if n > 1 && n < 1000 && must(UnitaryDiamondCopiesFromPhases(a, n-1)) >= 2 {
				t.Fatal("minimal")
			}
		case "unitary_diamond_copies_from_phases":
			n := copiesCount(i[0])
			d := must(UnitaryDiamondCopiesFromPhases(a, n))
			prev := max(n, 2) - 1
			if d < must(UnitaryDiamondCopiesFromPhases(a, prev)) || !closeValue(must(UnitaryDiamondCopiesFromPhases(a, 1)), must(UnitaryDiamondFromPhases(a)), 8) {
				t.Fatal("copy monotonicity")
			}
			if !closeValue(must(UnitaryDiscriminationCopiesFromPhases(T(0.5), a, n)), (1+d*T(0.5))*T(0.5), 8) {
				t.Fatal("copy success")
			}
		}
	}
}

func TestCopiesForPerfectDiscriminationDepolarizingDiscriminationQubitPtmDiscriminationProperties(t *testing.T) {
	pauliDiscrimProperties[float64](t)
	pauliDiscrimProperties[float32](t)
	copiesProperties[float64](t)
	copiesProperties[float32](t)
}

func copiesCount(n int) uint32 {
	if n < 0 || uint64(n) > math.MaxUint32 {
		panic("copy count outside uint32")
	}
	return uint32(n)
}

func TestPauliChannelDiscriminationDepolarizingDiscriminationQubitPtmDiscriminationErrors(t *testing.T) {
	for _, c := range []struct {
		f, name string
		i       []int
		a       []float64
	}{
		{"pauli_channel_discrimination", "prior", []int{0}, []float64{2, 1, 0, 0, 0, 1, 0, 0, 0}},
		{"pauli_channel_discrimination", "n", []int{5}, []float64{0.5, 1, 0, 0, 0, 1, 0, 0, 0}},
		{"pauli_channel_discrimination", "p", []int{1}, []float64{0.5, 1, 0, 0, 1, 0, 0, 0}},
		{"pauli_channel_discrimination", "q", []int{1}, []float64{0.5, 1, 0, 0, 0, 2, 2, 2, 2}},
		{"depolarizing_discrimination", "d", []int{0}, []float64{0.5, 0.5, 0.5}},
		{"qubit_ptm_discrimination", "b", nil, []float64{0.5, 0, 0, 0, math.NaN(), math.NaN(), math.NaN()}},
	} {
		_, err := discrimEval(c.f, c.i, c.a)
		assertTwirlError(t, err, c.name)
		a32 := make([]float32, len(c.a))
		for k, x := range c.a {
			a32[k] = float32(x)
		}
		_, err = discrimEval(c.f, c.i, a32)
		assertTwirlError(t, err, c.name)
	}
}
