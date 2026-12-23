package main

import (
	"fmt"

	"fixture/sample"
)

func attempt(what string, calculate func() string) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func number[T uint8 | uint32](calculate func() T) func() string {
	return func() string { return fmt.Sprint(calculate()) }
}

func show(option sample.Option[uint8]) string {
	if value, some := option.Get(); some {
		return fmt.Sprintf("Some(%d)", value)
	}
	return "None"
}

func option(calculate func() sample.Option[uint8]) func() string {
	return func() string { return show(calculate()) }
}

func main() {
	type byteOption = sample.Option[uint8]
	for wide := range 256 {
		a := uint8(wide)
		attempt("sum", number(func() uint8 { return sample.Sum(a) }))
		attempt("value_of_break", number(func() uint8 { return sample.ValueOfBreak(a) }))
		attempt("returned_from_loops", number(func() uint8 { return sample.ReturnedFromLoops(a) }))
		attempt("value_at_the_end", option(func() byteOption { return sample.ValueAtTheEnd(a) }))
		attempt("value_with_a_label", number(func() uint8 { return sample.ValueWithALabel(a) }))
		attempt("condition_with_statements", number(func() uint8 { return sample.ConditionWithStatements(a) }))
		attempt("condition_with_a_label", number(func() uint8 { return sample.ConditionWithALabel(a) }))
		attempt("assigned_in_a_loop", number(func() uint8 { return sample.AssignedInALoop(a) }))
		attempt("unused_value", option(func() byteOption { return sample.UnusedValue(a) }))
		for _, step := range []sample.Step{
			sample.StepStop{}, sample.StepSkip{}, sample.StepBack{Field0: 0}, sample.StepBack{Field0: 7}, sample.StepBack{Field0: 60},
		} {
			attempt("left_from_a_match", number(func() uint8 { return sample.LeftFromAMatch(a, step) }))
		}
		for _, limit := range []byteOption{
			sample.None[uint8](), sample.Some[uint8](0), sample.Some[uint8](90), sample.Some[uint8](130), sample.Some[uint8](255),
		} {
			attempt("fields", func() string {
				counter := sample.Fields(sample.Counter{Number: a, Limit: limit})
				return fmt.Sprintf("(%d, %s)", counter.Number, show(counter.Limit))
			})
		}
		for _, b := range []uint8{0, 1, 2, 3, 4, 5, 8, 100} {
			attempt("labels", number(func() uint8 { return sample.Labels(a, b) }))
			attempt("condition_with_a_question", option(func() byteOption { return sample.ConditionWithAQuestion(a, b) }))
		}
	}
	for _, pair := range [][2]uint32{{0, 0}, {12, 18}, {4_000_000_000, 3_000_000_000}, {17, 5}} {
		attempt("largest_divisor", number(func() uint32 { return sample.LargestDivisor(pair[0], pair[1]) }))
	}
	for _, a := range []bool{false, true} {
		attempt("without_end", func() string {
			sample.WithoutEnd(a)
			return "()"
		})
	}
}
