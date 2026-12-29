package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.Collected()
	sample.Stopped()
	sample.Iterated()
	sample.Extended()
	sample.Places()
	sample.Operands()
	sample.Closures()
	sample.EarlyReturns()
	sample.Copies()
	sample.Keys()
	sample.OwnMethods()
	attempt("place", func() { sample.WithoutAPlace(0) })
	attempt("place", func() { sample.WithoutAPlace(1) })
	attempt("value", func() { sample.WithoutAValue(1) })
	attempt("value", func() { sample.WithoutAValue(2) })
	attempt("division", func() { sample.Division([]uint8{5, 2}) })
	attempt("division", func() { sample.Division([]uint8{5, 0, 2}) })
	attempt("overflow", func() { sample.Division([]uint8{5, 56, 2}) })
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
