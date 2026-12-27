package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
a := []c{{Re: 4}, {}, {}, {Re: 9}}
out := make([]c, 4)
if err := diamond.PsdSqrt(2, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
}
