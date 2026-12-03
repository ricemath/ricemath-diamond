package diamond_test

import (
	"errors"
	"fmt"

	diamond "github.com/ricemath/ricemath-diamond-rust/go"
)

// Each example uses the first matching row of tests/fixtures/values.tsv.
func ExampleChoiFromKraus() {
	// docs:start
	kraus := []diamond.Complex[float64]{
		{Re: -0.07513857632875443, Im: 0.15907873213291168},
		{Re: -0.7200555205345154, Im: 0.6712437868118286},
	}
	out := make([]diamond.Complex[float64], 4)
	if err := diamond.ChoiFromKraus(1, 2, kraus, out); err != nil {
		panic(err)
	}
	for i, z := range out {
		fmt.Printf("J[%d]: %.10g %.10g\n", i, z.Re, z.Im)
	}
	// docs:end

	// Output:
	// J[0]: 0.03095184867 0
	// J[1]: 0.1608845572 -0.06410921676
	// J[2]: 0.1608845572 0.06410921676
	// J[3]: 0.969048174 0
}

func ExampleHermitianEigenvalues() {
	a := []diamond.Complex[float64]{
		{Re: -0.3651694357395172, Im: 0.0},
	}
	values := make([]float64, 1)
	if err := diamond.HermitianEigenvalues(1, a, values); err != nil {
		panic(err)
	}
	fmt.Printf("eigenvalues: %.10g\n", values[0])
	// Output:
	// eigenvalues: -0.3651694357
}

func ExampleTraceNorm() {
	a := []diamond.Complex[float64]{
		{Re: 1.3431483507156372, Im: 0.0},
	}
	value, err := diamond.TraceNorm(1, a)
	if err != nil {
		panic(err)
	}
	fmt.Printf("trace norm: %.10g\n", value)
	// Output:
	// trace norm: 1.343148351
}

func ExamplePauliTwirl() {
	j := []diamond.Complex[float64]{
		{Re: 0.7670229077339172, Im: 0.0},
		{Re: 0.15094423294067383, Im: 0.02673179656267166},
		{Re: -0.012233157642185688, Im: -0.15367189049720764},
		{Re: 0.16890719532966614, Im: 0.2834569811820984},
		{Re: 0.15094423294067383, Im: -0.02673179656267166},
		{Re: 0.23297707736492157, Im: 0.0},
		{Re: 0.040739547461271286, Im: 0.006828543730080128},
		{Re: 0.012233157642185688, Im: 0.15367189049720764},
		{Re: -0.012233157642185688, Im: 0.15367189049720764},
		{Re: 0.040739547461271286, Im: -0.006828543730080128},
		{Re: 0.3827090561389923, Im: 0.0},
		{Re: -0.4139097034931183, Im: 0.13305234909057617},
		{Re: 0.16890719532966614, Im: -0.2834569811820984},
		{Re: 0.012233157642185688, Im: -0.15367189049720764},
		{Re: -0.4139097034931183, Im: -0.13305234909057617},
		{Re: 0.6172909736633301, Im: 0.0},
	}
	out := make([]float64, 4)
	if err := diamond.PauliTwirl(1, j, out); err != nil {
		panic(err)
	}
	fmt.Printf("Pauli probabilities: %.10g %.10g %.10g %.10g\n", out[0], out[1], out[2], out[3])
	// Output:
	// Pauli probabilities: 0.430532068 0.1742913071 0.1335517596 0.2616248727
}

func Example_errors() {
	// docs:start
	err := diamond.HermitianEigenvalues[float64](0, nil, nil)
	fmt.Printf("invalid input: %t\n", errors.Is(err, diamond.ErrInvalidInput))
	var input *diamond.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field: %s; reason: %s\n", input.Name, input.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: d; reason: must be in 1 ..= MAX_DIM
	// error: invalid input d: must be in 1 ..= MAX_DIM
}
