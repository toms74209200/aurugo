package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("sum_of_literals", sample.SumOfLiterals())
	for _, a := range []uint32{0, 1, 2, 100, 198, 199, 200, 201, 1000} {
		fmt.Println("ladder", a, sample.Ladder(a), sample.SumInCallsInLadder(a))
	}
}
