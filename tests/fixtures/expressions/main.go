package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	for _, a := range []bool{false, true} {
		for _, b := range []bool{false, true} {
			for _, c := range []bool{false, true} {
				fmt.Println("logic", a, b, c, sample.OrOfAnd(a, b, c), sample.AndOfOr(a, b, c), sample.EqualOnTheLeft(a, b, c), sample.EqualOnTheRight(a, b, c), sample.GroupedOnTheRight(a, b, c))
			}
		}
	}
	for _, a := range []int16{math.MinInt16, -5, -4, -1, 0, 4, 5, 127, math.MaxInt16} {
		fmt.Println("literal_on_the_left", a, sample.LiteralOnTheLeft(a))
		for _, b := range []int16{math.MinInt16, -1, 0, math.MaxInt16} {
			fmt.Println("negated_comparison", a, b, sample.NegatedComparison(a, b))
		}
	}
	fmt.Println("literals_only", sample.LiteralsOnly())
	fmt.Println("lowest", sample.Lowest())
	for _, a := range []uint8{0, 1, 2, 3, 4, 10, 11, 255} {
		fmt.Println("match", a, sample.Match(a))
		for _, b := range []uint8{0, 10, 11, 255} {
			fmt.Println("calls", a, b, sample.CallsInCalls(a, b), sample.Highest(a, b))
		}
	}
}
