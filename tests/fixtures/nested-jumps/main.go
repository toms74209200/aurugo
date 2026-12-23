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
			attempt("break_before_return", func() any { return sample.BreakBeforeReturn(a, b) })
			attempt("break_before_value", func() any { return sample.BreakBeforeValue(a, b) })
			attempt("break_of_the_outer_loop", func() any { return sample.BreakOfTheOuterLoop(a, b) })
			attempt("break_in_a_match", func() any { return sample.BreakInAMatch(a, b) })
			attempt("break_without_value", func() any { return sample.BreakWithoutValue(a, b) })
			attempt("return_in_return", func() any { return sample.ReturnInReturn(a, b) })
			attempt("return_in_break", func() any { return show(sample.ReturnInBreak(a, b)) })
			attempt("break_in_a_condition", func() any { return sample.BreakInACondition(a, b) })
			attempt("break_in_bounds", func() any { return sample.BreakInBounds(a, b) })
			attempt("assignment_in_assignment", func() any { return sample.AssignmentInAssignment(a, b) })
			attempt("assignment_of_a_loop", func() any { return sample.AssignmentOfALoop(a, b) })
			attempt("assignment_to_a_field", func() any { return sample.AssignmentToAField(a, b) })
			attempt("operands_around_jumps", func() any { return sample.OperandsAroundJumps(a, b) })
		}
	}
}
