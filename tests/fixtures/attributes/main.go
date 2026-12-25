package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("half", sample.Half(9), sample.OldHalf(7))
	for _, way := range []sample.Way{sample.WayStill{}, sample.WayBy{Field0: 3}, sample.WayTo{X: 250}} {
		place := sample.Moved(sample.Place{X: 1, Y: 2}, way)
		fmt.Println("moved", place.X, place.Y, sample.WaySteps(way))
	}
	fmt.Println("twice", sample.WayTwice(sample.WayBy{Field0: 4}))
	fmt.Println("count", sample.Count([]string{"a", "b"}))
	sums := sample.Sums([]uint8{2, 5})
	fmt.Print("sums [")
	for index, sum := range sums {
		if index > 0 {
			fmt.Print(", ")
		}
		fmt.Print(sum)
	}
	fmt.Println("]")
}
