package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, n := range []uint32{1, 3, 5, 15} {
		fmt.Println("fizz", sample.Fizz(n))
	}
	for _, a := range []sample.Option[uint8]{sample.None[uint8](), sample.Some(uint8(1))} {
		for _, b := range []sample.Option[uint8]{sample.None[uint8](), sample.Some(uint8(2))} {
			fmt.Println("options", sample.Options(a, b))
		}
	}
	for _, a := range []sample.Option[string]{sample.None[string](), sample.Some("one")} {
		for _, b := range []sample.Result[uint8, string]{sample.Ok[string](uint8(5)), sample.Err[uint8]("error")} {
			fmt.Println("borrowed", sample.Borrowed(a, b))
		}
	}
	shapes := []sample.Shape{sample.ShapeSquare{Field0: 2}, sample.ShapeRectangle{Width: 3, Height: 5}, sample.ShapeEmpty{}}
	for _, a := range shapes {
		for _, b := range shapes {
			fmt.Println("shapes", sample.Shapes(a, b))
		}
	}
	type pair = sample.Tuple2[uint8, uint8]
	fmt.Println("nested", sample.Nested(0, true, pair{Field0: 1, Field1: 2}))
	fmt.Println("nested", sample.Nested(3, true, pair{Field0: 2, Field1: 9}))
	fmt.Println("nested", sample.Nested(3, true, pair{Field0: 3, Field1: 8}))
	fmt.Println("nested", sample.Nested(3, false, pair{Field0: 4, Field1: 9}))
	for _, a := range []uint8{0, 1, 3, 4} {
		fmt.Println("once", sample.Once(a))
		fmt.Println("unread", sample.Unread(a))
		fmt.Println("guarded", sample.Guarded(a, 7))
		fmt.Println("changed", sample.Changed(a))
		fmt.Println("one", sample.One(a))
		fmt.Println("swapped", sample.Swapped(a, 2))
		fmt.Println("holes", sample.Holes(a))
		fmt.Println("whole", sample.Whole(a))
		fmt.Println("typed", sample.Typed(a))
		fmt.Println("first_change", sample.FirstChange(a))
	}
	fmt.Println("texts", sample.Texts("a", []uint8{1}))
	fmt.Println("texts", sample.Texts("a", []uint8{4, 5}))
	fmt.Println("texts", sample.Texts("b", []uint8{3, 5}))
	fmt.Println("texts", sample.Texts("d", []uint8{3, 5}))
	fmt.Println("numbers", sample.Numbers(-1, 'a'))
	fmt.Println("numbers", sample.Numbers(-2, 'a'))
	fmt.Println("numbers", sample.Numbers(-1, 'b'))
	fmt.Println("early", sample.Early(sample.Some(uint8(3))) == sample.Some(uint8(4)))
	fmt.Println("early", sample.Early(sample.None[uint8]()) == sample.None[uint8]())
	fmt.Println("joined", sample.Joined("s", "t"))
	fmt.Println("branches", sample.Branches(true))
	fmt.Println("branches", sample.Branches(false))
	fmt.Println("walked", sample.Walked(map[uint8]pair{1: {Field0: 2, Field1: 3}, 4: {Field0: 5, Field1: 6}}))
}
