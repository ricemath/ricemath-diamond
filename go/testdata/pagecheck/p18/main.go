package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
p := []float64{1, 0, 0, 0}
q := []float64{0.9, 0.05, 0.025, 0.025}
d, err := diamond.PauliChannelDiamond(1, p, q)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", d)
}
