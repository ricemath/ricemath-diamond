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
x := []c{{}, {Re: 1}, {Re: 1}, {}}
d, err := diamond.UnitaryDiamondQubit(id, x)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
}
