package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
dist, err := diamond.DepolarizingDiamond(2, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", dist)
}
