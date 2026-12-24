package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func show(what string, calculate func() string) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func flags(isSet bool) sample.Flags {
	return sample.Flags{Rows: []uint16{5, 258}, IsSet: isSet}
}

func main() {
	bytes := []uint8{0, 1, 2, 3, 5, 9, 64, 127, 128, 200, 254, 255}
	for _, a := range bytes {
		fmt.Println("of_literals", sample.OfLiterals(a))
		for _, b := range bytes {
			fmt.Println("with_arithmetic", sample.WithArithmetic(a, b))
			fmt.Println("compared", sample.Compared(a, b))
			fmt.Println("patterns", sample.Patterns(a, b))
			fmt.Println("compound", sample.Compound(a, b))
			for _, c := range bytes {
				fmt.Println("precedence", sample.Precedence(a, b, c))
			}
		}
	}
	for _, a := range []int16{math.MinInt16, -300, -7, -1, 0, 1, 90, math.MaxInt16} {
		for _, b := range []int16{math.MinInt16, -110, -1, 0, 3, math.MaxInt16} {
			fmt.Println("complements", sample.Complements(a, b))
		}
	}
	for _, a := range []int64{math.MinInt64, -300, -1, 0, 1, 300, math.MaxInt64} {
		fmt.Println("of_signed_literals", sample.OfSignedLiterals(a))
	}
	for _, a := range []uint32{0, 1, 6, math.MaxUint32} {
		for _, b := range []uint32{0, 3, 70_000, math.MaxUint32} {
			fmt.Println("of_references", sample.OfReferences(a, b))
		}
	}
	values := []uint8{1, 2, 4, 9}
	fmt.Println("literal_index", sample.LiteralIndex(values))
	show("index_of_all_bits", func() string { return fmt.Sprint(sample.IndexOfAllBits(values)) })
	for a := range uint(9) {
		fmt.Println("index_of_some_bits", sample.IndexOfSomeBits(values, a))
	}
	show("order_of_integers", func() string { return fmt.Sprint(sample.OrderOfIntegers(6, 3, values)) })
	fmt.Println("order_of_integers", sample.OrderOfIntegers(6, 3, []uint8{8, 8, 8, 8, 8, 8, 8, 8}))
	bools := []bool{false, true}
	for _, a := range bools {
		fmt.Println("skipped", sample.Skipped(false, nil))
		show("never_skipped", func() string { return fmt.Sprint(sample.NeverSkipped(a, nil)) })
		fmt.Println("never_skipped", sample.NeverSkipped(a, []bool{true, true, true, true}))
		for _, b := range bools {
			fmt.Println("both_sides", sample.BothSides(a, b))
			fmt.Println("blocks_on_the_right", sample.BlocksOnTheRight(a, b))
			for _, c := range bools {
				fmt.Println("of_bools", sample.OfBools(a, b, c))
				fmt.Println("compound_bools", sample.CompoundBools(a, b, c))
			}
		}
		for index := range uint(3) {
			show("compound_places", func() string {
				changed := sample.CompoundPlaces(flags(a), index, 9)
				return fmt.Sprint(changed.Rows[0], " ", changed.Rows[1], " ", changed.IsSet)
			})
		}
		changed := flags(a)
		fmt.Println("toggle_twice", changed.ToggleTwice(6))
		fmt.Println("rows", changed.Rows[0], changed.IsSet)
		for _, values := range [][]uint16{{12, 9, 65_535}, {12, 9}} {
			found, _ := sample.TypedLater(values, a).Get()
			fmt.Println("typed_later", found)
		}
	}
}
