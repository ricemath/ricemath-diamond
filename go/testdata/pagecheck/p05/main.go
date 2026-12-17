package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
a := []c{{Re: 1}, {}, {}, {Re: -1}}
norm, err := diamond.TraceNorm(2, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", norm)
}
