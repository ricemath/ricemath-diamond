package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
d, err := diamond.UnitaryDiamondFromPhases([]float64{0, math.Pi / 2})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
}
