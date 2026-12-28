package main

import (
	"fmt"
	"math"
	"slices"

	"fixture/sample"
)

func main() {
	bounds := []uint{0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12}
	largest := []uint{math.MaxUint - 1, math.MaxUint, math.MaxInt, math.MaxInt + 1}
	every := slices.Concat(bounds, largest)
	for _, start := range every {
		for _, end := range every {
			for length := range 5 {
				fmt.Println(start, end, length)
				sample.OfSlices([]uint8{7, 8, 9, 10}[:length], start, end)
			}
			for _, text := range []string{"", "abc", "aé€😀", "€"} {
				sample.OfTexts(text, start, end)
			}
			sample.OfOtherReceivers(start, end)
			sample.ByValues([]uint8{7, 8, 9}, start, end)
		}
	}
	for _, start := range bounds {
		for _, end := range bounds {
			fmt.Println(start, end)
			for _, values := range [][]uint8{{1, 2, 3, 4}, {1}, {}} {
				sample.InOrder(values, start, end)
				sample.WhatComesAfter(values, start, end)
			}
			sample.BesideChanges(start, end)
		}
	}
	checkThatAppendingKeepsTheWhole()
}

func checkThatAppendingKeepsTheWhole() {
	values := []uint8{1, 2, 3}
	if _ = append(sample.Leading(values, 2), 9); values[2] != 3 {
		fmt.Println("appending to a part changes", values)
	}
}
