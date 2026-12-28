package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func main() {
	sample.Uses()
	sample.Keys(3)
	sample.Values()
	sample.Vectors()
	sample.Structs()
	sample.Read()
	sample.Orders()
	sample.ChangedKeys(1)
	sample.EarlyExits()
	attempt("missing", func() { sample.Missing(&map[uint8]uint8{}) })
	attempt("message", func() { sample.MissingWithAMessage(&map[uint8]uint8{}, "value") })
	attempt("argument", func() { sample.MissingBeforeAnArgument(&map[uint8][]uint8{}) })
	attempt("overflow", func() { sample.Overflow(&map[uint8]uint8{}) })
	attempt("before", func() { sample.OverflowBeforeTheEntry(&map[uint8]sample.Stats{}, 0) })
	attempt("default", func() { sample.OverflowInTheDefault(&map[uint8]uint8{}, 0) })
	attempt("no map", func() { sample.NoMap(&[]map[uint8]uint8{}) })
}

func attempt(what string, run func()) {
	defer func() {
		if message := recover(); message != nil {
			text := fmt.Sprint(message)
			if strings.Contains(text, "index out of range") {
				text = "index"
			}
			fmt.Printf("%s panics: %v\n", what, text)
		}
	}()
	run()
	fmt.Println(what, "returned")
}
