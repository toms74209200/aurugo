package main

import (
	"fmt"

	"fixture/sample"
)

func color(color sample.Color) string {
	switch color {
	case sample.ColorRed:
		return "red"
	case sample.ColorDarkGreen:
		return "dark green"
	case sample.ColorBlue:
		return "blue"
	}
	return "no color"
}

func shape(shape sample.Shape) string {
	switch shape := shape.(type) {
	case sample.ShapeDot:
		return "dot"
	case sample.ShapeSquare:
		return fmt.Sprint("square ", shape.Field0)
	case sample.ShapeLine:
		return fmt.Sprintf("line %d %d %d %d %s", shape.From.X, shape.From.Y, shape.To.X, shape.To.Y, color(shape.Type))
	case sample.ShapeLabel:
		return "label " + shape.Field0 + " " + shape.Field1
	case sample.ShapeEmpty:
		return "empty"
	}
	return "no shape"
}

func list(of sample.List) string {
	switch of := of.(type) {
	case sample.ListEnd:
		return "end"
	case sample.ListPair:
		return fmt.Sprint(of.Field0, ", ", list(of.Field1))
	case sample.ListInside:
		return "holder of " + list(of.Field0.List)
	}
	return "no list"
}

func attempt(what string, calculate func() string) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println(what, "stops:", message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func shapes() []sample.Shape {
	line := func(x int8, color sample.Color) sample.Shape {
		return sample.ShapeLine{From: sample.Point{X: x, Y: 2}, To: sample.Point{X: 3, Y: 4}, Type: color}
	}
	return []sample.Shape{
		sample.ShapeDot{},
		sample.ShapeEmpty{},
		sample.ShapeSquare{Field0: 0},
		sample.ShapeSquare{Field0: 7},
		line(1, sample.ColorRed),
		line(2, sample.ColorRed),
		line(1, sample.ColorBlue),
		sample.ShapeLabel{Field0: "a", Field1: "b"},
		sample.ShapeLabel{Field0: "a", Field1: "c"},
	}
}

func main() {
	for _, a := range []bool{false, true} {
		fmt.Println("dark", color(sample.Dark(a)))
	}
	for _, color := range []sample.Color{sample.ColorRed, sample.ColorDarkGreen, sample.ColorBlue} {
		fmt.Println("is_red", sample.IsRed(color))
	}
	for _, a := range []uint8{0, 127, 128} {
		attempt("square", func() string { return shape(sample.Square(a)) })
	}
	for _, a := range []sample.Point{{X: 1, Y: 2}, {X: 3, Y: 3}, {X: 28, Y: 1}, {X: 1, Y: 28}, {X: 28, Y: 29}, {X: -100, Y: -100}, {X: -29, Y: 0}} {
		attempt("line", func() string { return shape(sample.Line(a.X, a.Y)) })
		attempt("order", func() string { return shape(sample.Order(a.X, a.Y)) })
	}
	fmt.Println("label", shape(sample.Label("text")))
	for _, a := range shapes() {
		fmt.Println("literals", sample.Literals(a))
		for _, b := range shapes() {
			fmt.Println("same", sample.Same(a, b))
			fmt.Println("same_drawing", sample.SameDrawing(sample.DrawingOf(a), sample.DrawingOf(b)))
			fmt.Println("same_drawing", sample.SameDrawing(sample.DrawingOf(a), sample.Drawing{Color: sample.ColorRed, Shape: b}))
		}
	}
	fmt.Println("between_literals", sample.BetweenLiterals())
	for _, a := range []sample.Units{sample.UnitsPlain, sample.UnitsBraces, sample.UnitsParentheses} {
		fmt.Println("of_units", sample.OfUnits(a))
	}
	first := sample.Lists(sample.ListEnd{})
	fmt.Println("lists", list(first))
	second := sample.Lists(first)
	fmt.Println("lists", list(second))
	fmt.Println("lists", list(sample.Lists(second)))
}
