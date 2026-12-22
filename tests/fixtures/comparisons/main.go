package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	for _, a := range []uint8{0, 1, 254, 255} {
		for _, b := range []uint8{0, 1, 254, 255} {
			fmt.Println("larger_of", a, b, sample.LargerOf(a, b))
		}
	}
	for _, value := range []int32{math.MinInt32, -1, 0, 5, math.MaxInt32} {
		fmt.Println("within", value, sample.Within(value, 0, 5))
	}
	for _, a := range []bool{false, true} {
		for _, b := range []bool{false, true} {
			fmt.Println("differs", a, b, sample.Differs(a, b))
		}
	}
}
