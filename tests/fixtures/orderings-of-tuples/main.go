package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

type (
	pair   = sample.Tuple2[uint8, uint8]
	three  = sample.Tuple3[uint8, uint8, uint8]
	inside = sample.Tuple2[float64, string]
	nested = sample.Tuple2[rune, inside]
	text   = sample.Tuple2[uint8, string]
)

func main() {
	for a := range uint8(3) {
		for b := range uint8(3) {
			fmt.Println("less", sample.Less(pair{a, 1}, pair{b, a}))
			fmt.Println("greater", sample.Greater(pair{a, 1}, pair{b, a}))
			fmt.Println("single", sample.Single(sample.Tuple1[int8]{Field0: 1}, sample.Tuple1[int8]{Field0: int8(b)}))
			fmt.Println("generic", sample.Generic(a, b))
			fmt.Println("guard", sample.Guard(pair{a * 3, 6}, pair{b * 3, a * 4}))
			for c := range uint8(2) {
				fmt.Println("less_or_equal", sample.LessOrEqual(three{1, a, 1}, three{1, b, c}))
			}
		}
		fmt.Println("known_later", sample.KnownLater(a))
		fmt.Println("changed", sample.Changed(a))
		fmt.Println("calls", sample.Calls(a+1))
		for _, b := range []string{"a", "b", "c"} {
			fmt.Println("literals", sample.Literals(a, b, 'c'))
			fmt.Println("literals", sample.Literals(a, b, 'd'))
		}
	}
	for _, a := range []float64{1.5, 2.5, math.NaN()} {
		for _, b := range []float64{1.5, math.NaN()} {
			for _, text := range []string{"", "a", "b"} {
				first := nested{'a', inside{a, "a"}}
				second := nested{'a', inside{b, text}}
				fmt.Println("greater_or_equal", sample.GreaterOrEqual(first, second))
			}
		}
	}
	for _, a := range []pair{{0, 0}, {1, 5}, {3, 4}, {7, 7}} {
		fmt.Println("conditions", sample.Conditions(a, []pair{{0, 9}, {1, 4}, {3, 3}}))
	}
	fmt.Println("largest", sample.Largest([]text{{1, "b"}, {2, "a"}, {2, "b"}}))
}
