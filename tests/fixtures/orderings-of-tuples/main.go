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
			fmt.Println("less", sample.Less(pair{Field0: a, Field1: 1}, pair{Field0: b, Field1: a}))
			fmt.Println("greater", sample.Greater(pair{Field0: a, Field1: 1}, pair{Field0: b, Field1: a}))
			fmt.Println("single", sample.Single(sample.Tuple1[int8]{Field0: 1}, sample.Tuple1[int8]{Field0: int8(b)}))
			fmt.Println("generic", sample.Generic(a, b))
			fmt.Println("guard", sample.Guard(pair{Field0: a * 3, Field1: 6}, pair{Field0: b * 3, Field1: a * 4}))
			for c := range uint8(2) {
				fmt.Println("less_or_equal", sample.LessOrEqual(three{Field0: 1, Field1: a, Field2: 1}, three{Field0: 1, Field1: b, Field2: c}))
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
				first := nested{Field0: 'a', Field1: inside{Field0: a, Field1: "a"}}
				second := nested{Field0: 'a', Field1: inside{Field0: b, Field1: text}}
				fmt.Println("greater_or_equal", sample.GreaterOrEqual(first, second))
			}
		}
	}
	for _, a := range []pair{{Field0: 0, Field1: 0}, {Field0: 1, Field1: 5}, {Field0: 3, Field1: 4}, {Field0: 7, Field1: 7}} {
		fmt.Println("conditions", sample.Conditions(a, []pair{{Field0: 0, Field1: 9}, {Field0: 1, Field1: 4}, {Field0: 3, Field1: 3}}))
	}
	fmt.Println("largest", sample.Largest([]text{{Field0: 1, Field1: "b"}, {Field0: 2, Field1: "a"}, {Field0: 2, Field1: "b"}}))
}
