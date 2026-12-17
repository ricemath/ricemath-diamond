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
diff := make([]c, 16)
for i := range diff {
	diff[i] = c{Re: jx[i].Re - ji[i].Re, Im: jx[i].Im - ji[i].Im}
}
sigma := []c{{Re: 0.5}, {}, {}, {Re: 0.5}}
low, err := diamond.LowerAt(2, 2, diff, sigma)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", low)
}
