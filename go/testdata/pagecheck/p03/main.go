package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
a := []c{{Re: 2}, {Re: 1}, {Re: 1}, {Re: 2}}
values := make([]float64, 2)
vectors := make([]c, 4)
if err := diamond.HermitianEigen(2, a, values, vectors); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n%.6f\n", values, vectors)
}
