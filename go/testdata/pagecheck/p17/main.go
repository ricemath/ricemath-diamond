package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
d, err := diamond.PauliDiagonalDiamond(1, []float64{0.5, -0.25, 0.25, 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
}
