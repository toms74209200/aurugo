package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	points := []sample.Point{{X: 1, Y: 2}, {X: 2, Y: 1}, {X: -3, Y: 7}}
	for _, a := range points {
		copied := sample.Copied(a)
		fmt.Println("copied", copied.X, copied.Y)
		fmt.Println("field", sample.Field(a))
		for _, b := range points {
			fmt.Println("equal", sample.Equal(a, b))
			for _, first := range []bool{false, true} {
				either := sample.InBranches(first, a, b)
				fmt.Println("in_branches", either.X, either.Y)
			}
		}
	}
	sides := []sample.Side{sample.SideLeft{}, sample.SideRight{Field0: 0}, sample.SideRight{Field0: 1}}
	for _, a := range sides {
		for _, b := range sides {
			fmt.Println("same_side", sample.SameSide(a, b))
		}
	}
	for _, a := range []string{"", "a", "ab"} {
		fmt.Println("text", sample.Text(a, "ab"))
	}
}
