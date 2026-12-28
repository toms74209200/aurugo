package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func attempt(name string, run func()) {
	defer func() {
		if recover() != nil {
			fmt.Println("stops")
		}
	}()
	fmt.Println(name)
	run()
}

func main() {
	all := []uint8{7, 8, 1, 3}
	for start := range uint(4) {
		for end := range uint(5) {
			numbers := sample.Range[uint]{Start: start, End: end}
			attempt("shown", func() { sample.Shown(start, end) })
			attempt("places", func() { sample.Places(start, end) })
			for value := range uint(4) {
				attempt("asked", func() { sample.Asked(numbers, value) })
			}
			for length := range 5 {
				values := all[:length:length]
				copied := func() []uint8 { return append([]uint8{}, values...) }
				attempt("chains", func() { sample.Chains(numbers, values) })
				attempt("sliced", func() { sample.Sliced(values, numbers) })
				attempt("sliced_through", func() {
					sample.SlicedThrough(values, sample.RangeInclusive[uint]{Start: start, End: end})
				})
				attempt("sliced_from", func() {
					sample.SlicedFrom(values, sample.RangeFrom[uint]{Start: start})
				})
				attempt("sliced_by_calls", func() { sample.SlicedByCalls(copied(), start) })
				attempt("reversed", func() { fmt.Println(sample.Reversed(copied(), numbers)) })
			}
			attempt("text_of", func() { fmt.Println(sample.TextOf("aéb", numbers)) })
		}
	}
	largest := uint(math.MaxUint)
	for _, start := range []uint{0, largest} {
		attempt("sliced_through", func() {
			sample.SlicedThrough(all, sample.RangeInclusive[uint]{Start: start, End: largest})
		})
	}
	for end := range uint8(5) {
		attempt("in_turn", func() { sample.InTurn(end) })
		attempt("copies", func() {
			left := sample.Copies(sample.Range[uint8]{Start: 1, End: end})
			fmt.Printf("%d..%d\n", left.Start, left.End)
		})
	}
	for _, a := range []uint8{0, 8, 9, 10, 253, 255} {
		attempt("lengths", func() { sample.Lengths(a, int8(a)) })
		if a > 250 {
			attempt("to_the_largest", func() { sample.ToTheLargest(a) })
		}
	}
	for _, start := range []float64{0, 1.5, math.NaN()} {
		for _, end := range []float64{1.5, math.Inf(1), math.NaN()} {
			for _, value := range []float64{0, 1.5, math.NaN()} {
				attempt("of_floats", func() { sample.OfFloats(start, end, value) })
			}
		}
	}
}
