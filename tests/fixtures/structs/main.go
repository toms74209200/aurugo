package main

import (
	"fmt"

	"fixture/sample"
)

func show(what string, shape sample.Shape) {
	fmt.Println(what, "=", shape.Name, shape.Origin.X, shape.Origin.Y, shape.Type)
}

func attempt[T any](what string, calculate func() T) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println(what, "stops:", message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	for _, first := range []bool{false, true} {
		a := sample.Shape{Name: "a", Origin: sample.Point{X: 1, Y: -2}, Type: 3}
		b := sample.Shape{Name: "b", Origin: sample.Point{X: 4, Y: -5}, Type: 6}
		show("same", sample.Same(a))
		fmt.Println("lower", sample.Lower(a))
		fmt.Println("lower", sample.Lower(b))
		fmt.Println("length", sample.Length(a))
		show("either", sample.Either(first, a, b))
		fmt.Println("of_branches", sample.OfBranches(first, a, b))
		fmt.Println("field_at_the_end", sample.FieldAtTheEnd(first, sample.Point{X: 1, Y: 2}, sample.Point{X: 3, Y: 4}))
		fmt.Println("borrowed", sample.Borrowed(first, sample.Point{X: 1, Y: 2}, sample.Point{X: 3, Y: 4}))
	}
	fmt.Println("sum", sample.Sum(sample.Point{X: 7, Y: -3}))
	for _, point := range []sample.Point{{X: 1, Y: 1}, {X: 1, Y: 2}, {X: 28, Y: 1}, {X: 1, Y: 28}, {X: 28, Y: 29}} {
		a := sample.Shape{Name: "a", Origin: sample.Point{X: point.X, Y: 0}, Type: 0}
		b := sample.Shape{Name: "b", Origin: sample.Point{X: 0, Y: point.Y}, Type: 0}
		attempt("order", func() bool { return sample.Order(a, b) })
	}
	var _ sample.Nothing = sample.Empty(sample.Nothing{})
}
