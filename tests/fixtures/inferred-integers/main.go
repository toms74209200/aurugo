package main

import (
	"fmt"

	"fixture/sample"
)

func show[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	fmt.Println("literals", sample.Literals())
	functions := []struct {
		name string
		call func(bool) bool
	}{
		{"above", sample.Above},
		{"below", sample.Below},
		{"opposite", sample.Opposite},
		{"chain", sample.Chain},
		{"unused", sample.Unused},
		{"declared_first", sample.DeclaredFirst},
		{"from_block", sample.FromBlock},
		{"from_break", sample.FromBreak},
		{"matched", sample.Matched},
		{"elements", sample.Elements},
		{"entries", sample.Entries},
		{"options", sample.Options},
		{"results", sample.Results},
		{"fields", sample.Fields},
		{"functions", sample.Functions},
		{"references", sample.References},
		{"from_match", func(over bool) bool { return sample.FromMatch(over, 0) }},
	}
	for _, over := range []bool{false, true} {
		for _, function := range functions {
			show(fmt.Sprint(function.name, " ", over), func() bool { return function.call(over) })
		}
		for _, a := range []uint8{1, 2} {
			show(fmt.Sprint("from_match ", over, " ", a), func() bool { return sample.FromMatch(over, a) })
		}
	}
	for _, a := range []uint8{0, 1, 2, 3, 7, 8} {
		show(fmt.Sprint("ranges ", a), func() uint { return sample.Ranges(a) })
		show(fmt.Sprint("variants ", a), func() bool { return sample.Variants(a) })
	}
}
