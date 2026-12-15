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
id := []c{{Re: 1}, {}, {}, {Re: 1}}
jx, ji := make([]c, 16), make([]c, 16)
if err := diamond.ChoiOfUnitary(2, x, jx); err != nil {
	panic(err)
}
if err := diamond.ChoiOfUnitary(2, id, ji); err != nil {
	panic(err)
}
b, err := diamond.DistanceBounds(2, 2, jx, ji)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", b.Lower, b.Upper)
}
