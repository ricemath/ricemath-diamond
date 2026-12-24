package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
id := []c{{Re: 1}, {}, {}, {Re: 1}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, id, j); err != nil {
	panic(err)
}
f, err := diamond.AverageGateFidelity(2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", f)
}
