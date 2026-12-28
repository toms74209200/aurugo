package main

import (
	"fmt"

	"fixture/sample"
)

func attempt(name string, a any, run func()) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", stopped)
		}
	}()
	fmt.Println(name, a)
	run()
}

func main() {
	for _, a := range []uint8{0, 1, 6, 100, 247, 248, 249, 250, 251, 252, 253, 254, 255} {
		attempt("mapped", a, func() { sample.Mapped(a) })
		attempt("sought", a, func() { sample.Sought(a) })
		attempt("while_it_holds", a, func() { sample.WhileItHolds(a) })
		attempt("counted", a, func() { fmt.Println(sample.Counted(a)) })
		attempt("first_from", a, func() {
			fmt.Println(sample.FirstFrom(a, func(x uint8) bool { return x == 254 }))
		})
		for _, count := range []uint{0, 1, 2, 3, 4, 5, 256} {
			attempt("by_number", a, func() { sample.ByNumber(a, count) })
		}
		for length := range 5 {
			values := []uint8{7, 8, 9, 10}[:length]
			attempt("numbered", a, func() { sample.Numbered(a, values) })
			attempt("numbered_first", a, func() { sample.NumberedFirst(a, values) })
			attempt("in_turn", a, func() { sample.InTurn(a, values) })
			attempt("chained", a, func() { sample.Chained(a, values) })
			attempt("held", a, func() { sample.Held(a, length == 2, values) })
		}
		if a > 100 {
			attempt("to_the_largest", a, func() { sample.ToTheLargest(a) })
			attempt("counted_to_the_largest", a, func() { sample.CountedToTheLargest(a) })
		}
	}
	for _, a := range []int8{-128, -1, 0, 124, 125, 126, 127} {
		attempt("signed", a, func() { sample.Signed(a) })
	}
	for _, a := range []rune{'a', 0xd7fe, 0xd7ff, 0xe000, 0x10fffd, 0x10ffff} {
		for count := range uint(4) {
			attempt("characters", count, func() { sample.Characters(a, count) })
		}
	}
	for length := range 5 {
		values := []uint8{7, 0, 9, 0}[:length]
		attempt("literals", length, func() { sample.Literals(values) })
		attempt("after", length, func() {
			if found, some := sample.After(values, 2).Get(); some {
				fmt.Println(found)
			} else {
				fmt.Println(-1)
			}
		})
	}
}
