package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("swapped", sample.Swapped(3, 4))
	fmt.Println("fibonacci", sample.Fibonacci(50))
	fmt.Println("greatest_divisor", sample.GreatestDivisor(48, 180))
	pair := sample.Pair{First: 5, Second: sample.Tuple2[uint8, string]{Field0: 6, Field1: "old"}}
	pair = sample.Places(pair, []uint8{1, 20, 3})
	fmt.Println("places", pair.First, pair.Second.Field0, pair.Second.Field1)
	pair.Turn()
	fmt.Println("turn", pair.First, pair.Second.Field0, pair.Second.Field1)
	for _, c := range []bool{true, false} {
		fmt.Println("assigned_later", sample.AssignedLater(c))
	}
	for _, c := range []sample.Option[uint8]{sample.None[uint8](), sample.Some(uint8(0)), sample.Some(uint8(3))} {
		if chosen, some := sample.Chosen(c).Get(); some {
			fmt.Println("chosen", chosen)
		}
	}
}
