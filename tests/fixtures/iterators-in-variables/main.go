package main

import (
	"fmt"
	"slices"

	"fixture/sample"
)

func main() {
	values, others := []int32{1, 2, 3, 4, 5, 6}, []int32{10, 20, 30, 40, 50, 60}
	fmt.Println(sample.NextThenLoop(slices.Clone(values)))
	fmt.Println(sample.NeverAsked(values))
	fmt.Println(sample.SubjectOfAMatch(values))
	fmt.Println(sample.Conditions(values))
	fmt.Println(sample.Conditions(values[:5]))
	fmt.Println(sample.Operands(values))
	fmt.Println(sample.Nested([]int32{1, 3, 2, 5, 4, 6}))
	fmt.Println(sample.ThroughAReference(values))
	fmt.Println(sample.Chosen(values, others, true))
	fmt.Println(sample.Chosen(values, others, false))
	fmt.Println(sample.Captured(values, others))
	fmt.Println(sample.ReplacedReference(values))
	fmt.Println(sample.ReplacedBesideSeveralClosures(values))
	fmt.Println(sample.ReplacedInALoop(values))
	fmt.Println(sample.Names(slices.Clone(values)))
	counter := sample.CounterNew(1)
	next, _ := counter.Next().Get()
	fmt.Println(next)
	fmt.Println(counter.Map(func(count int32) int32 { return count * 10 }))
}
