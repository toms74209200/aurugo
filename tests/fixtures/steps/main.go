package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func attempt(name string, step uint, run func()) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", stopped)
		}
	}()
	fmt.Println(name, step)
	run()
}

func main() {
	for _, step := range []uint{0, 1, 2, 3, 5, 200, 300, math.MaxUint} {
		for length := range 7 {
			values := []int32{1, 2, 3, 4, 5, 6}[:length]
			attempt("forwards", step, func() { sample.Forwards(values, step) })
			attempt("one_by_one", step, func() { sample.OneByOne(values, step) })
			attempt("from_the_end", step, func() { sample.FromTheEnd(values, step) })
			attempt("never_asked", step, func() { sample.NeverAsked(values, step) })
			attempt("elements", step, func() { sample.Elements(values) })
			attempt("places", step, func() { sample.Places(uint(length), step) })
		}
		for _, start := range []uint8{0, 3, 250, 255} {
			for _, end := range []uint8{0, 7, 254, 255} {
				attempt("bytes", step, func() { sample.Bytes(start, end, step) })
			}
			for count := range uint(4) {
				attempt("without_an_end", step, func() { sample.WithoutAnEnd(start, step, count) })
			}
		}
		for _, start := range []int8{math.MinInt8, -1, 5} {
			for _, end := range []int8{math.MinInt8, 0, 126, math.MaxInt8} {
				attempt("signed", step, func() { sample.Signed(start, end, step) })
			}
		}
		for _, end := range []rune{'a', 0xd7ff, 0xe003} {
			attempt("characters", step, func() { sample.Characters(end, step) })
		}
	}
	for _, step := range []uint{1, 3_000_000_000, 4_294_967_295} {
		for _, start := range []int64{math.MinInt64, -3_000_000_000, 0, math.MaxInt64 - 9_000_000_000} {
			for _, end := range []int64{math.MinInt64, 6_000_000_000, 6_000_000_001, math.MaxInt64} {
				attempt("far", step, func() { sample.Far(start, end, step) })
			}
		}
		for _, start := range []uint64{0, 5, math.MaxUint64 - 9_000_000_000, math.MaxUint64} {
			for _, end := range []uint64{0, 6_000_000_005, 6_000_000_006, math.MaxUint64} {
				attempt("far_unsigned", step, func() { sample.FarUnsigned(start, end, step) })
			}
		}
	}
}
