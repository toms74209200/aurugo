package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println(sample.Largest(nil))
	fmt.Println(sample.Largest([]uint8{3, 9, 8}))
	for a := range uint8(6) {
		fmt.Println(sample.Same(a, true), sample.Same(a, false))
		fmt.Println(sample.Named(a))
		fmt.Println(sample.BeforeTheChange(int8(a) - 3))
	}
	for _, a := range []int32{-1, 0, 5, 9, 10} {
		fmt.Println(sample.Between(sample.Limits{Low: 0, High: sample.Some[int32](9)}, a))
		fmt.Println(sample.Between(sample.Limits{Low: 5, High: sample.None[int32]()}, a))
	}
}
