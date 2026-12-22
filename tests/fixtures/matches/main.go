package main

import (
	"fmt"

	"fixture/sample"
)

var colors = []sample.Color{sample.ColorRed, sample.ColorGreen, sample.ColorBlue}

func shapes() []sample.Shape {
	dot := sample.ShapeDot{}
	square := sample.ShapeSquare{Field0: 9}
	redDot := sample.ShapePainted{Field0: sample.ColorRed, Field1: dot}
	blueSquare := sample.ShapePainted{Field0: sample.ColorBlue, Field1: square}
	shapes := []sample.Shape{dot}
	for side := range uint8(6) {
		shapes = append(shapes, sample.ShapeSquare{Field0: side})
	}
	for _, size := range [][2]uint8{{1, 1}, {1, 7}, {7, 1}, {3, 4}, {4, 4}} {
		shapes = append(shapes, sample.ShapeRectangle{Width: size[0], Height: size[1]})
	}
	for _, color := range colors {
		for _, inside := range []sample.Shape{dot, square, redDot, blueSquare} {
			shapes = append(shapes, sample.ShapePainted{Field0: color, Field1: inside})
		}
	}
	return append(shapes,
		sample.ShapeNamed{Name: "", IsRound: true},
		sample.ShapeNamed{Name: "abc", IsRound: true},
		sample.ShapeNamed{Name: "round", IsRound: true},
		sample.ShapeNamed{Name: "round", IsRound: false},
	)
}

func paths() []sample.Path {
	return []sample.Path{
		sample.PathClosed{},
		sample.PathOpen{},
		sample.PathUnknown{},
		sample.PathCurve{Field0: 9, Field1: 5, Field2: 7},
		sample.PathCurve{Field0: 1, Field1: 4, Field2: 1},
		sample.PathCurve{Field0: 8, Field1: 1, Field2: 6},
		sample.PathCurve{Field0: 2, Field1: 7, Field2: 0},
		sample.PathCurve{Field0: 3, Field1: 6, Field2: 2},
	}
}

func stops(call func()) (stopped bool) {
	defer func() { stopped = recover() != nil }()
	call()
	return false
}

func main() {
	for _, color := range colors {
		fmt.Println("number", sample.Number(color))
		fmt.Println("is_warm", sample.IsWarm(color))
		fmt.Println("names", sample.Names(color, 5))
		for _, shape := range shapes() {
			fmt.Println("in_operands", sample.InOperands(color, shape))
		}
	}
	for _, shape := range shapes() {
		fmt.Println("area", sample.Area(shape))
		fmt.Println("borrowed", sample.Borrowed(shape))
		fmt.Println("first_arm", sample.FirstArm(shape))
	}
	for _, margin := range []int8{1, 2, -3} {
		for _, shape := range shapes() {
			fmt.Println("fields", sample.Fields(sample.Frame{Shape: shape, Margin: margin}))
		}
	}
	for _, path := range paths() {
		fmt.Println("start", sample.Start(path))
	}
	for _, path := range paths() {
		fmt.Println("end", sample.End(path))
	}
	for _, path := range paths() {
		fmt.Println("between", sample.Between(path))
	}
	for _, path := range paths() {
		fmt.Println("ends", sample.Ends(path))
	}
	for value := -128; value < 128; value++ {
		fmt.Println("of_integer", sample.OfInteger(int8(value)))
	}
	for _, text := range []string{"", "\"\\\n", "é", "日本", "e"} {
		fmt.Println("of_text", sample.OfText(text))
	}
	for _, left := range []bool{false, true} {
		for _, right := range []bool{false, true} {
			fmt.Println("of_bool", sample.OfBool(left, right))
		}
	}
	for _, pair := range [][2]uint8{{0, 1}, {1, 1}, {2, 3}, {3, 2}} {
		fmt.Println("evaluated_once", sample.EvaluatedOnce(pair[0], pair[1]))
	}
	for _, pair := range [][2]uint8{{1, 0}, {1, 1}, {9, 3}} {
		fmt.Println("only_binding", sample.OnlyBinding(pair[0], pair[1]))
		fmt.Println("lazy", sample.Lazy(pair[0], pair[1]))
	}
	for _, call := range []func(){
		func() { sample.OnlyBinding(0, 1) },
		func() { sample.OnlyBinding(0, 0) },
		func() { sample.EvaluatedOnce(1, 0) },
	} {
		fmt.Println("stops", stops(call))
	}
	for _, call := range []func(){
		func() { sample.Number(0) },
		func() { sample.Area(nil) },
	} {
		if !stops(call) {
			fmt.Println("a value of no variant is taken for one")
		}
	}
}
