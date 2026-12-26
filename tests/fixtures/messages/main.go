package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	texts := []string{"", "a", "é値", "e\u0301", "abcdefgh", "%d\n"}
	for _, text := range texts {
		for _, number := range []int32{0, -7, 7, 1234567} {
			show("plain", sample.Plain(text, int64(number), number > 0))
			fmt.Printf("texts [%s]\n", sample.Texts(text, number > 0))
			sample.Printed(text, number)
			sample.PrintedToStderr(text, number)
			for _, width := range []uint{0, 1, 3, 12} {
				fmt.Printf("widths [%s]\n", sample.Widths(text, number, width))
			}
		}
		for _, count := range []uint8{0, 1, 255} {
			show("arguments", sample.Arguments(text, count))
		}
	}
	fmt.Printf("numbers [%s]\n", sample.Numbers(0, 0))
	fmt.Printf("numbers [%s]\n", sample.Numbers(-1, 12))
	fmt.Printf("numbers [%s]\n", sample.Numbers(math.MinInt32, math.MaxUint64))
	fmt.Printf("widths [%d]\n", len(sample.Widths("a", -1, 65534)))
	show("order", sample.Order([]uint8{8, 9}))
	show("order_of_operands", sample.OrderOfOperands(4, 5))
	fmt.Printf("text_after_a_condition %t\n", sample.TextAfterACondition(true))
	fmt.Printf("text_after_a_condition %t\n", sample.TextAfterACondition(false))
	show("known_later", sample.KnownLater(true))
	show("known_later", sample.KnownLater(false))
	fmt.Printf("added [%s]\n", sample.Added([]string{"a", "é"}))
	fmt.Printf("over_lines [%s]\n", sample.OverLines(1))
	fmt.Printf("fmt [%s]\n", sample.Fmt(1, 2))
	fmt.Printf("joined_literals [%s]\n", sample.JoinedLiterals())
}

func show(what string, texts []string) {
	for _, text := range texts {
		fmt.Printf("%s [%s]\n", what, text)
	}
}
