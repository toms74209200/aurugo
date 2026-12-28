package main

import (
	"fixture/sample"
	"fmt"
	"math"
)

func main() {
	for _, value := range []int32{math.MinInt32, -4, -3, -1, 0, 1, 2, 5, 8, 9, 10, math.MaxInt32 - 1, math.MaxInt32} {
		for _, b := range []uint8{0, '`', 'a', 'z', '{', 254, 255} {
			sample.Integers(value, b, math.MaxUint64-uint64(b/127))
		}
	}
	characters := []rune{0, '`', 'a', 'z', '{', 0xd7ff, 0xe000, 0xe001, 0x10ffff}
	floats := []float64{
		math.NaN(),
		math.Inf(-1),
		-math.MaxFloat64,
		-0.5,
		math.Copysign(0, -1),
		0,
		math.SmallestNonzeroFloat64,
		0.5,
		9007199254740992,
		math.MaxFloat64,
		math.Inf(1),
	}
	for start := range floats {
		for end := range floats {
			sample.WithoutAStartOfFloats(floats[start], floats[end])
			for value := range floats {
				sample.Floats(floats[value], floats[start], floats[end])
				if start < 9 && end < 9 && value < 9 {
					sample.Characters(characters[value], characters[start], characters[end])
				}
			}
		}
	}
	for _, value := range []float32{
		float32(math.NaN()),
		float32(math.Inf(-1)),
		-math.MaxFloat32,
		float32(math.Copysign(0, -1)),
		0,
		math.SmallestNonzeroFloat32,
		0.1,
		0.3,
		math.MaxFloat32,
		float32(math.Inf(1)),
	} {
		sample.Singles(value)
	}
	for value := range 9 {
		b := []uint8{0, 96, 97, 255}[value%4]
		sample.WithoutAnEnd(int32(value), b, characters[value], floats[value])
		sample.WithoutAStart(int32(value), b, characters[value])
		fmt.Println(sample.Filled([]uint8{7, 8, 9}, uint(value)))
	}
	for at := range uint(5) {
		span := sample.Span{Start: at, End: at + 1, Bytes: make([]uint8, at)}
		fmt.Println(span.Holds(at), span.Holds(at+1))
		fmt.Println(span.HoldsAfterAMove(), span.FitsAfterAMove())
		fmt.Println(span.Start, span.End, len(span.Bytes))
	}
	for _, value := range []int32{0, 1, 4, 5, 6, 9, 10} {
		sample.InOrder(value, false)
		sample.InOrder(value, true)
		sample.Changed(value)
		sample.Closures([]int32{-1, 0, 1, 2, 3, 4, 5, 6}, value)
	}
	none := sample.None[int32]()
	for _, value := range []sample.Option[int32]{none, sample.Some(int32(1)), sample.Some(int32(5)), sample.Some(int32(10)), sample.Some(int32(19)), sample.Some(int32(28)), sample.Some(int32(29))} {
		for _, end := range []sample.Option[int32]{none, sample.Some(int32(0)), sample.Some(int32(6)), sample.Some(int32(20))} {
			if found, some := sample.FirstWithin(value, end).Get(); some {
				fmt.Printf("Some(%d)\n", found)
			} else {
				fmt.Println("None")
			}
		}
	}
}
