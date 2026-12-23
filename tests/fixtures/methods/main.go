package main

import (
	"fmt"

	"fixture/sample"
)

func attempt[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	fmt.Println(what, calculate())
}

func main() {
	for _, pair := range [][2]uint32{{0, 0}, {1, 2}, {5, 3}, {4294967295, 1}} {
		x, y := pair[0], pair[1]
		attempt("of_point", func() uint32 { return sample.OfPoint(x, y) })
		attempt("of_call", func() uint32 { return sample.OfCall(x, y) })
		attempt("of_literal", func() uint32 { return sample.OfLiteral(x) })
		attempt("with_path", func() uint32 { return sample.WithPath(x, y) })
		attempt("of_reference", func() uint32 {
			shelf := sample.ShelfLabeled("a").With(x)
			return sample.OfReference(sample.PointNew(x, y), shelf, sample.ShapeSquare{Field0: y})
		})
		attempt("of_shelf", func() bool { return sample.OfShelf(x, y) })
		attempt("first", func() uint32 { return sample.First(x) })
		attempt("of_shape", func() uint32 { return sample.OfShape(x, y) })
		attempt("in_order", func() uint32 { return sample.InOrder(x) })
		attempt("in_question", func() uint32 {
			value, _ := sample.InQuestion(sample.Some(sample.PointNew(x, y))).Get()
			return value
		})
		attempt("of_elements", func() uint32 {
			return sample.OfElements([]sample.Point{sample.PointNew(x, y), sample.PointNew(1, 1)}, uint(x))
		})
	}
	for count := range uint32(5) {
		fmt.Println("lights", sample.Lights(count))
	}
	_, some := sample.InQuestion(sample.None[sample.Point]()).Get()
	fmt.Println("in_question", !some)
	fmt.Println("of_field", sample.OfField(sample.ShelfLabeled("abc").With(1)))
	fmt.Println("depth", sample.Depth())
	fmt.Println("node", sample.Node{Value: 1}.Depth())
	fmt.Println("light", sample.LightGreen.Next().Next().IsRed())
	fmt.Println("empty", sample.ShapeArea(sample.ShapeWidened(sample.ShapeEmpty{}, 1)))
	point := sample.PointNew(6, 7)
	fmt.Println("point", point.IsLarge(), point.GetX(), point.Y)
}
