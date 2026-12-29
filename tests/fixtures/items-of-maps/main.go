package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.OneOrder()
	sample.Consumed()
	sample.Patterns()
	sample.Loops()
	sample.Lazy()
	sample.NewTargets()
	sample.Operands()
	sample.Sources()
	sample.Kinds()
	sample.Copies()
	sample.ChangedBetween()
	sample.KnownLater()
	sample.OwnMethods()
	sample.Places()
	attempt("total", func() { sample.Total(5) })
	attempt("total", func() { sample.Total(200) })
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
