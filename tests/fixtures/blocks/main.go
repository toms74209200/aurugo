package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func show[T any](what string, calculate func() T) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println(what, "stops:", message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	for _, which := range []bool{false, true} {
		show(fmt.Sprintf("literals_in_branches %t", which), func() int64 { return sample.LiteralsInBranches(which) })
		for _, a := range []uint8{0, 1, 7, 255} {
			show(fmt.Sprintf("if_in_let %d %t", a, which), func() uint8 { return sample.IfInLet(a, which) })
		}
		for _, a := range []int16{math.MinInt16, -1, 0, 5, math.MaxInt16} {
			show(fmt.Sprintf("if_before_an_operator %d %t", a, which), func() int16 { return sample.IfBeforeAnOperator(a, which) })
		}
	}
	for _, a := range []uint8{0, 3, 6, 7, 10, 115, 200, 255} {
		show(fmt.Sprintf("literals_in_blocks %d", a), func() uint8 { return sample.LiteralsInBlocks(a) })
		show(fmt.Sprintf("shadow_in_blocks %d", a), func() uint8 { return sample.ShadowInBlocks(a) })
		show(fmt.Sprintf("block_at_the_end %d", a), func() uint8 { return sample.BlockAtTheEnd(a) })
		show(fmt.Sprintf("count_down %d", a), func() uint8 { return sample.CountDown(a) })
		for _, b := range []uint8{0, 1, 3, 5, 100, 195} {
			show(fmt.Sprintf("ladder_of_blocks %d %d", a, b), func() uint8 { return sample.LadderOfBlocks(a, b) })
			for _, c := range []uint8{0, 6, 100, 255} {
				show(fmt.Sprintf("order_of_calculations %d %d %d", a, b, c), func() uint8 { return sample.OrderOfCalculations(a, b, c) })
			}
		}
	}
	for _, a := range []bool{false, true} {
		for _, b := range []bool{false, true} {
			for _, c := range []bool{false, true} {
				show(fmt.Sprintf("order_of_operands %t %t %t", a, b, c), func() uint8 { return sample.OrderOfOperands(a, b, c) })
				show(fmt.Sprintf("order_of_arguments %t %t %t", a, b, c), func() uint8 { return sample.OrderOfArguments(a, b, c) })
				show(fmt.Sprintf("order_of_comparison %t %t %t", a, b, c), func() bool { return sample.OrderOfComparison(a, b, c) })
				show(fmt.Sprintf("order_of_nested_blocks %t %t %t", a, b, c), func() uint8 { return sample.OrderOfNestedBlocks(a, b, c) })
				show(fmt.Sprintf("order_of_condition %t %t %t", a, b, c), func() uint8 { return sample.OrderOfCondition(a, b, c) })
				show(fmt.Sprintf("skipped_by_and %t %t %t", a, b, c), func() bool { return sample.SkippedByAnd(a, b, c) })
				show(fmt.Sprintf("skipped_by_or %t %t %t", a, b, c), func() bool { return sample.SkippedByOr(a, b, c) })
				show(fmt.Sprintf("skipped_in_operand %t %t %t", a, b, c), func() bool { return sample.SkippedInOperand(a, b, c) })
			}
		}
	}
}
