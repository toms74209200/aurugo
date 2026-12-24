package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println("known_numbers", sample.KnownNumbers())
	for index := range int32(6) {
		fmt.Println("numbers", sample.Numbers(sample.StatusOf(index)))
		fmt.Println("name", sample.Name(sample.StatusOf(index)))
	}
	names := map[sample.Level]string{1: "Low", 10: "High", 11: "Top"}
	levels := []sample.Level{sample.LevelOf(0), sample.LevelOf(1), sample.LevelOf(2)}
	for _, level := range levels {
		fmt.Println("describe", sample.Describe(level), names[level])
		for _, other := range levels {
			fmt.Println("is_above", sample.IsAbove(level, other))
		}
		fmt.Println("of_fields", sample.OfFields(sample.Report{Level: level, Status: sample.None[sample.Status]()}))
		for index := range int32(6) {
			status := sample.Some(sample.StatusOf(index))
			fmt.Println("of_fields", sample.OfFields(sample.Report{Level: level, Status: status}))
		}
	}
	fmt.Println("flags", sample.Flags(levels), sample.Flags(levels[1:2]))
	fmt.Println("of_an_index", sample.OfAnIndex(levels[1:], []uint8{1, 2, 3, 4, 5, 6, 7, 8, 9, 50}))
	for first := range uint8(3) {
		for second := range uint8(3) {
			fmt.Println("of_colors", sample.OfColors(sample.ColorOf(first), sample.ColorOf(second)))
		}
	}
	for _, brackets := range []sample.Brackets{sample.BracketsRound, sample.BracketsCurly, sample.BracketsMissing} {
		fmt.Println("of_brackets", sample.OfBrackets(brackets))
	}
}
