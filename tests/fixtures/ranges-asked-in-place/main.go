package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func attempt(name string, run func()) {
	defer func() {
		if recover() != nil {
			fmt.Println("stops")
		}
	}()
	fmt.Println(name)
	run()
}

func main() {
	bounds := [][2]int8{
		{0, 0},
		{0, 1},
		{0, 4},
		{1, 9},
		{5, 3},
		{math.MinInt8, math.MinInt8 + 3},
		{math.MaxInt8 - 3, math.MaxInt8},
		{math.MaxInt8, math.MinInt8},
	}
	for _, bound := range bounds {
		start, end := bound[0], bound[1]
		both := func() *sample.Range[int8] {
			return &sample.Range[int8]{Start: start, End: end}
		}
		fmt.Println(start, end)
		ids := sample.IdsNew(start, end)
		attempt("of_a_field", ids.OfAField)
		fmt.Println(ids.Left.Start, ids.Left.End)
		attempt("of_a_part", ids.OfAPart)
		numbers := both()
		attempt("in_the_order_written", func() { sample.InTheOrderWritten(numbers) })
		fmt.Println(numbers.Start, numbers.End)
		for _, limit := range []int8{-127, 1, 6, 125} {
			ids := sample.IdsNew(start, end)
			attempt("run", func() { sample.StateRun(&ids.State, limit) })
			attempt("in_conditions", func() { sample.InConditions(*both(), limit) })
			attempt("in_loops", func() { sample.InLoops(*both(), limit) })
			attempt("sought", func() { sample.Sought(both(), limit) })
		}
		for length := range 4 {
			numbers := both()
			values := []int8{7, 8, 9}[:length]
			attempt("through_chains", func() { sample.ThroughChains(numbers, values) })
			fmt.Println(numbers.Start, numbers.End)
		}
		for length := range 4 {
			values := []int8{7, 8, 9}[:length]
			attempt("by_their_count", func() { sample.ByTheirCount(both(), values) })
		}
		attempt("captured", func() { sample.Captured(*both()) })
	}
	ids := sample.IdsNew(0, 0)
	for range 5 {
		attempt("fresh", func() { fmt.Println(ids.GetFresh()) })
		fmt.Println(ids.Fresh.Start)
	}
	for _, start := range []uint8{0, 246, 247, 249, 252, 253, 255} {
		numbers := sample.RangeFrom[uint8]{Start: start}
		attempt("without_an_end", func() {
			sample.WithoutAnEnd(&numbers)
			fmt.Println(numbers.Start)
		})
	}
}
