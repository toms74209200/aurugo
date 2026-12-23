package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, side := range []uint8{2, 7} {
		shapes := sample.Shapes(side)
		for _, greeting := range sample.Greetings(shapes) {
			fmt.Println("greeting", greeting)
		}
		for _, shape := range shapes {
			fmt.Println("width", sample.Width(shape))
			fmt.Println("area", sample.Area(shape))
			fmt.Println("is dot", shape == sample.Shape(sample.ShapeDot{}))
		}
		fmt.Println("feet", sample.Width(sample.InFeet(side)))
	}
	var size sample.Size = sample.Wide()
	fmt.Println("wide", size.Area())
}
