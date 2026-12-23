package main

import (
	"fmt"

	"fixture/sample"
)

func attempt(what string, calculate func() any) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func show(option sample.Option[uint8]) string {
	if value, some := option.Get(); some {
		return fmt.Sprintf("Some(%d)", value)
	}
	return "None"
}

func main() {
	bytes := []uint8{0, 1, 2, 3, 4, 5, 8, 9, 10, 40, 100, 254, 255}
	for _, a := range bytes {
		for _, b := range bytes {
			attempt("without_value", func() any { return sample.WithoutValue(a, b) })
			attempt("result", func() any { return sample.Result(a, b) })
			attempt("values", func() any { return sample.Values(a, b) })
			attempt("in_braces", func() any { return sample.InBraces(a, b) })
			attempt("more_than_an_if", func() any { return sample.MoreThanAnIf(a, b) })
			attempt("conditions_with_blocks", func() any { return sample.ConditionsWithBlocks(a, b) })
			attempt("conditions_with_values", func() any { return sample.ConditionsWithValues(a, b) })
			attempt("conditions_in_order", func() any { return sample.ConditionsInOrder(a, b) })
			attempt("conditions_that_return", func() any { return show(sample.ConditionsThatReturn(a, b)) })
			attempt("names", func() any { return sample.Names(a, b) })
			attempt("after_match", func() any { return sample.AfterMatch(sample.Some(a), b) })
			attempt("jumps", func() any { return sample.Jumps(a, b) })
		}
		attempt("after_match", func() any { return sample.AfterMatch(sample.None[uint8](), a) })
	}
}
