package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
x := []c{{}, {Re: 1}, {Re: 1}, {}}
j := make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, j); err != nil {
	panic(err)
}
out := make([]float64, 4)
if err := diamond.PauliTwirl(1, j, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
}
