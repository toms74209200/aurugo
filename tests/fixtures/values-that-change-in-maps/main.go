package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	sample.OneOrder()
	sample.Sources()
	sample.Places()
	sample.Kinds()
	sample.PartsOfValues()
	sample.LeftEarly()
	sample.KeyThatIsReplaced()
	sample.NewTarget()
	sample.ForEach()
	sample.FoundFirst(1)
	sample.FoundFirst(3)
	attempt("overflow", func() { sample.Overflow(2) })
	attempt("overflow", func() { sample.Overflow(math.MaxInt32) })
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
