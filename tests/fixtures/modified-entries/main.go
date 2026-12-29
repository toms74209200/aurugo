package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.Numbers()
	sample.Results()
	sample.ValuesOfEveryKind()
	sample.OrderOfCalls()
	sample.ChangedOperands()
	sample.EarlyEnds()
	sample.Places()
	sample.BoxesBesideChanges()
	sample.OwnMethods()
	attempt("division", func() { sample.DivisionByZero(0, true) })
	attempt("division", func() { sample.DivisionByZero(1, true) })
	attempt("division", func() { sample.DivisionByZero(0, false) })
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
