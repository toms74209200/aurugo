package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func marked(sample.Mark) string {
	return "marked"
}

func areas(area sample.Area) string {
	return fmt.Sprintln(area.Area(), area.Doubled(), area.IsLarger(3), area.GetName())
}

func main() {
	for _, a := range []uint32{0, 1, 3, 9} {
		fmt.Println("of_square", sample.OfSquare(a, a+1))
		fmt.Println("of_size", sample.OfSize(sample.SizeSmall, a))
		fmt.Println("of_size", sample.OfSize(sample.SizeLarge, a))
		fmt.Println("of_shape", sample.OfShape(a))
		fmt.Println("names", strings.Join(sample.Names(a), " "))
		fmt.Println("ended", sample.AfterEnd(a))
		fmt.Print("areas ", areas(sample.SquareNew(a)))
		fmt.Println("shape", sample.ShapeDoubled(sample.ShapeWide{Field0: a, Field1: 2}))
	}
	fmt.Print("areas ", areas(sample.SizeSmall))
	fmt.Print("areas ", areas(sample.SizeLarge))
	fmt.Println(marked(sample.SquareNew(1)))
}
