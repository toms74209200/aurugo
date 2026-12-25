package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("steps_of", sample.StepsOf(4))
	fmt.Println("is_same", sample.IsSame(12, 2), sample.IsSame(12, 3))
	fmt.Println("grown", sample.Grown(3, 4))
	fmt.Println("larger", sample.Larger(3, 4))
	counts := sample.Counts([]string{"a", "bcd"})
	fmt.Println("counts", len(counts), counts["a"], counts["bcd"])
	fmt.Println("lists", sample.Lists(6))
}
