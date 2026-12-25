package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("sized", sample.Sized())
	fmt.Println("sum", sample.PlaceNew(4).Sum())
	fmt.Println("pair", sample.Pair{Field0: 5}.Field0)
	fmt.Println("length", sample.LevelLow.Length(), sample.LevelHigh.Length())
	fmt.Println("numbers", sample.Number(sample.LevelLow), sample.Number(sample.LevelHigh))
	fmt.Println("shadowed", sample.Shadowed(9))
	fmt.Println("chosen", sample.Chosen(), sample.ChosenLast())
	for _, value := range []uint8{2, 8} {
		fmt.Println("before_the_rest", sample.ChosenBeforeTheRest(value))
	}
	fmt.Println("with_items_inside", sample.WithItemsInside())
	listed := sample.Listed(3, 4)
	fmt.Println("listed", len(listed), listed[0], listed[1])
	pair := sample.Generic(6)
	fmt.Println("generic", pair.Field0, pair.Field1)
}
