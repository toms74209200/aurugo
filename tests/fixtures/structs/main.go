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
	for _, a := range []sample.Point{{X: 1, Y: 2}, {X: 28, Y: 1}, {X: 1, Y: 28}, {X: 28, Y: 29}, {X: -128, Y: 3}, {X: 2, Y: 3}, {X: 7, Y: 5}} {
		attempt("order_of_fields", func() sample.Point { return sample.OrderOfFields(a.X, a.Y) })
		attempt("order_of_plain_fields", func() sample.Point { return sample.OrderOfPlainFields(a.X, a.Y) })
		attempt("moved", func() sample.Point { return sample.Moved(a, 100) })
		attempt("parts_of_literals", func() int8 { return sample.PartsOfLiterals(a.X) })
		attempt("order_of_equality", func() bool { return sample.OrderOfEquality(a.X, a.Y) })
		attempt("conditions", func() uint8 { return sample.Conditions(a) })
		show("named_shape", sample.NamedShape("name", a.X))
	}
	for _, point := range []sample.Point{{X: 0, Y: 0}, {X: 1, Y: 1}, {X: 0, Y: 1}, {X: 2, Y: 2}} {
		fmt.Println("equal_to_literals", sample.EqualToLiterals(point))
		a := sample.Shape{Name: "a", Origin: point, Type: 3}
		for _, b := range []sample.Shape{{Name: "a", Type: 3}, {Name: "b", Type: 3}, {Name: "a", Origin: sample.Point{X: 1}, Type: 3}, {Name: "a", Type: 4}} {
			fmt.Println("equal", sample.Equal(a, b))
		}
	}
	for _, first := range []bool{false, true} {
		attempt("literals_in_branches", func() sample.Point { return sample.LiteralsInBranches(first) })
	}
	var _ sample.Nothing = sample.Empty(sample.Nothing{})
}
