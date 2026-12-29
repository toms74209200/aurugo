package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.Orders()
	sample.Answers()
	sample.Consumed()
	sample.Loops()
	sample.Operators()
	sample.NewSets()
	sample.Operands()
	sample.References()
	sample.Sources()
	sample.Kinds()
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
