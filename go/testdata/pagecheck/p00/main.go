package main

import (
	"fmt"

	diamond "ricemath.com/diamond"
)

func main() {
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
}
