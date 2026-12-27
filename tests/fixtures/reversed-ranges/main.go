package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

type integer interface {
	int | int8 | int64 | uint | uint8 | uint64
}

func attempt(what string, run func()) {
	defer func() {
		if recover() != nil {
			fmt.Println(" stops")
		}
	}()
	fmt.Println(what)
	run()
}

func pairs[T integer](function string, least, most T, run func(T, T)) {
	ends := []T{least, least + 1, least + 2, 0, 1, 3, most - 2, most - 1, most}
	for _, a := range ends {
		for _, b := range ends {
			fmt.Println(function, a, b)
			run(a, b)
		}
	}
}

func main() {
	pairs[uint8]("bytes", 0, math.MaxUint8, sample.Bytes)
	pairs[int8]("signed_bytes", math.MinInt8, math.MaxInt8, sample.SignedBytes)
	pairs[uint64]("numbers", 0, math.MaxUint64, sample.Numbers)
	pairs[int64]("signed_numbers", math.MinInt64, math.MaxInt64, sample.SignedNumbers)
	pairs[uint]("sizes", 0, math.MaxUint, sample.Sizes)
	pairs[int]("signed_sizes", math.MinInt, math.MaxInt, sample.SignedSizes)
	ends := []rune{0, 1, 'a', 0xd7fe, 0xd7ff, 0xe000, 0xe001, 0x10fffe, 0x10ffff}
	for _, a := range ends {
		for _, b := range ends {
			fmt.Println("characters", a, b)
			sample.Characters(a, b)
		}
	}
	sample.Literals()
	sample.NamesOfTheSmallestAndTheLargest()
	for a := range uint8(12) {
		fmt.Println("turns", a)
		sample.InParentheses(a)
		sample.Jumps(a)
		sample.AssignedVariable(a)
		fmt.Println(sample.WithoutVariable(a))
		sample.KeptByClosures(uint32(a))
		for b := range uint8(5) {
			sample.EqualNames(a, b)
			sample.ChangedBounds(sample.Limits{First: a, Last: b})
		}
	}
	for _, a := range []uint8{0, 1, 3, 201, 255} {
		for _, b := range []uint8{0, 1, 4, 201, 255} {
			attempt("order_of_bounds", func() { sample.OrderOfBounds(a, b) })
		}
	}
	for _, values := range [][]uint64{{}, {7}, {1, 2, 3}} {
		fmt.Println(sample.TypesKnownLater(values))
	}
}
