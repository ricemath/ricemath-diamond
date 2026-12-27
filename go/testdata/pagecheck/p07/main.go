package main

import (
	"fmt"
	"math"

	diamond "ricemath.com/diamond"
)

var _, _ = fmt.Sprint, math.Pi

func main() {
type c = diamond.Complex[float64]
rho := []c{{Re: 1}, {}, {}, {}}
sigma := []c{{Re: 0.5}, {}, {}, {Re: 0.5}}
p, err := diamond.HelstromSuccess(2, 0.5, rho, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", p)
}
