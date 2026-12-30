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
b, err := diamond.NewDiamondBounds(2, 2, j)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", b.Lower, b.Upper)
}
