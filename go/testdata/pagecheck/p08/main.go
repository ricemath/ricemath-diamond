package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
kraus := []c{{Re: 0.6}, {Re: 0.8}}
out := make([]c, 4)
if err := diamond.ChoiFromKraus(1, 2, kraus, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
}
