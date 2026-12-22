package main

import (
	"fmt"

	"fixture/sample"
)

func show(what string, shape sample.Shape) {
	fmt.Println(what, "=", shape.Name, shape.Origin.X, shape.Origin.Y, shape.Type)
}

func main() {
	for _, first := range []bool{false, true} {
		a := sample.Shape{Name: "a", Origin: sample.Point{X: 1, Y: -2}, Type: 3}
		b := sample.Shape{Name: "b", Origin: sample.Point{X: 4, Y: -5}, Type: 6}
		show("same", sample.Same(a))
		show("either", sample.Either(first, a, b))
		fmt.Println("borrowed", sample.Borrowed(first, sample.Point{X: 1, Y: 2}, sample.Point{X: 3, Y: 4}))
	}
	var _ sample.Nothing = sample.Empty(sample.Nothing{})
}
