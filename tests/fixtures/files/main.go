package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	square := func(length uint8) sample.Shape {
		return sample.ShapeSquare{Field0: sample.SideNew(length)}
	}
	pair := sample.ShapePair{Field0: []sample.Shape{square(1), square(2)}}
	fmt.Println(sample.Total([]sample.Shape{square(3), pair}))
	fmt.Println(sample.Total([]sample.Shape{}))
	for a := uint8(4); a < 9; a++ {
		fmt.Println(a, sample.IsEven(a), sample.IsSeven(a))
	}
}
