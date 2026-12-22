package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	for _, a := range []int64{math.MinInt64, 0, math.MaxInt64 - 1, math.MaxInt64} {
		fmt.Println("comparison", a, sample.TypeFromComparison(a))
	}
	for _, a := range []uint64{0, math.MaxUint64 - 1, math.MaxUint64} {
		fmt.Println("argument", a, sample.TypeFromArgument(a))
	}
	for _, highest := range []bool{false, true} {
		fmt.Println("result", highest, sample.TypeFromResult(highest))
	}
	for _, a := range []uint8{0, 1, 100, 101, 254, 255} {
		fmt.Println("other_local", a, sample.TypeFromOtherLocal(a))
		fmt.Println("other_type", a, sample.ShadowWithOtherType(a))
		fmt.Println("never_read", a, sample.NeverRead(a))
		for _, inside := range []bool{false, true} {
			fmt.Println("branches", a, inside, sample.ShadowInBranches(a, inside))
		}
	}
	for _, r := range []uint8{0, 1} {
		for _, b := range []bool{false, true} {
			for _, upper := range []bool{false, true} {
				fmt.Println("go_words", r, b, upper, sample.GoWords(0, r, b, upper))
			}
		}
	}
}
