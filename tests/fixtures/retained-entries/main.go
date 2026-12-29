package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.Numbers()
	sample.OrderOfCalls()
	sample.Texts()
	sample.Vectors()
	sample.Structs()
	sample.Enums()
	sample.Options()
	sample.Boxes()
	sample.Tuples()
	sample.Nested()
	sample.Keys()
	sample.Fields()
	sample.GivenClosures()
	sample.Operands()
	attempt("division", func() { sample.DivisionByZero(0) })
	attempt("division", func() { sample.DivisionByZero(1) })
	attempt("overflow", func() { sample.Overflow(255) })
	attempt("overflow", func() { sample.Overflow(254) })
}

func attempt(what string, run func()) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "panicked")
		}
	}()
	run()
	fmt.Println(what, "returned")
}
