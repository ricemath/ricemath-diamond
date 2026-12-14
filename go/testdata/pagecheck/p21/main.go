package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
p, err := diamond.UnitaryDiscriminationFromPhases(0.5, []float64{0, math.Pi})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", p)
}
