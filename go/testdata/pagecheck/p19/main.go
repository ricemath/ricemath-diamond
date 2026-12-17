package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
d, err := diamond.QubitPtmDiamond([]float64{1, 1, 1}, []float64{0.9, 0.9, 0.9})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
}
