package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	inside := int32(6)
	items := []int32{1, 2, 3}
	for _, c := range []bool{true, false} {
		fmt.Println(sample.OfTheIssue(c, "d"))
		fmt.Println(sample.Numbers(c, 1, 2), sample.Numbers(c, 101, 2))
		fmt.Println(sample.Coerced(c, "text", &inside, items))
		fmt.Println(sample.Objects(c))
		fmt.Println(sample.OfTypes(c, "text", 8))
		fmt.Println(sample.Inside(c, "text", 8))
		fmt.Println(sample.ByClosures(c, "text", 8))
		fmt.Println(sample.OfArguments(c, "text", 8))
		held, inside := sample.Held[int32]{Value: 2}, sample.Held[int32]{Value: 3}
		fmt.Println(sample.Structs(c, held, &inside))
	}
}
