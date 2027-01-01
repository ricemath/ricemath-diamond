package main

import (
	"errors"
	"fmt"

	diamond "ricemath.com/diamond"
)

func main() {
	a := []diamond.Complex[float64]{{Re: 1}, {Re: 2}, {Re: 0}, {Re: 1}}
	values := make([]float64, 2)
	err := diamond.HermitianEigenvalues(2, a, values)
	var bad *diamond.InvalidInputError
	fmt.Println(errors.Is(err, diamond.ErrInvalidInput), errors.As(err, &bad))
	fmt.Println(bad.Name)
}
