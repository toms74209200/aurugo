package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	values := []int32{1, 2, 3, 4, 5}
	names := []string{"one", "two", "three"}
	shelf := sample.ShelfNew()
	sample.Numbered(values, shelf.Take(2))
	sample.Numbered(nil, nil)
	sample.NumberedWithChanges([]int32{5, 6, 7, 8})
	fmt.Println(sample.Indexes(values))
	fmt.Println(sample.NumbersKept([]int32{5, 60, 70, 80}))
	sample.NumberedText("aé b\nc d\n\ne")
	sample.Limits([]int32{7, 8})
	sample.AskedAgain(values)
	sample.SharedSource(values, []int32{10, 20, 30, 40})
	sample.Pairs(values, names, "xÿz")
	sample.Chains([]int32{1, 2}, []int32{3}, shelf.Take(1))
	sample.Order(values)
	one, two := int32(1), int32(2)
	sample.Held(one, two, values)
	sample.Ended([]int32{5, 2, 0}, values)
	change := func(value int32) int32 {
		fmt.Println("change", value)
		return 10 / value
	}
	sample.AskedByIndex([]int32{5, 2, 0}, []int32{3, 4}, change, shelf.Take(2))
	sample.AskedByIndex([]int32{1}, []int32{1, 5, 2, 3}, change, shelf.Take(2))
	loud := []sample.Loud{sample.LoudNew(2), sample.LoudNew(5), sample.LoudNew(0)}
	sample.ClonedByIndex(loud, []int32{1, 2}, "ab")
	sample.InSteps([]int32{3, 4, 5}, []int32{1, 2, 4, 0})
	heaviest, _ := shelf.Heaviest().Get()
	fmt.Printf("Some(%d) %d\n", heaviest, shelf.Rising())
	fmt.Println(len(shelf.Take(2)), shelf.Zip("name"))
}
