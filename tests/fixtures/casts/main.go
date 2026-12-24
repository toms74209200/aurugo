package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	for _, a := range []int8{math.MinInt8, -1, 0, 1, 77, math.MaxInt8, -100} {
		fmt.Println("of_i8", sample.OfI8(a))
	}
	for _, a := range []uint8{0, 1, 129, math.MaxUint8} {
		fmt.Println("of_u8", sample.OfU8(a))
	}
	for _, a := range []int16{math.MinInt16, -1, 0, 1, 77, math.MaxInt16, -100} {
		fmt.Println("of_i16", sample.OfI16(a))
	}
	for _, a := range []uint16{0, 1, 129, math.MaxUint16, 300} {
		fmt.Println("of_u16", sample.OfU16(a))
	}
	for _, a := range []int32{math.MinInt32, -1, 0, 1, 77, math.MaxInt32, -300, 65_535} {
		fmt.Println("of_i32", sample.OfI32(a))
	}
	for _, a := range []uint32{0, 1, 129, math.MaxUint32, 300, 65_535, 65_536} {
		fmt.Println("of_u32", sample.OfU32(a))
	}
	for _, a := range []int64{math.MinInt64, -1, 0, 1, 77, math.MaxInt64, -300, 65_535, 1 << 40, -(1 << 33) - 1} {
		fmt.Println("of_i64", sample.OfI64(a))
	}
	for _, a := range []uint64{0, 1, 129, math.MaxUint64, 300, 65_535, 65_536, 1 << 40, 1 << 63} {
		fmt.Println("of_u64", sample.OfU64(a))
	}
	for _, a := range []int{math.MinInt64, -1, 0, 1, 77, math.MaxInt64, -300, 65_535, 1 << 40, -(1 << 33) - 1} {
		fmt.Println("of_isize", sample.OfIsize(a))
	}
	for _, a := range []uint{0, 1, 129, math.MaxUint64, 300, 65_535, 65_536, 1 << 40, 1 << 63} {
		fmt.Println("of_usize", sample.OfUsize(a))
	}
	for _, a := range []bool{false, true} {
		fmt.Println("of_bool", sample.OfBool(a, 2), sample.OfBool(a, 3))
	}
	numbers := []int32{math.MinInt32 + 1, -70_000, -300, -129, -1, 0, 1, 4, 127, 128, 255, 256, 300, 65_535, math.MaxInt32 - 1}
	for _, a := range numbers {
		fmt.Println("chains", sample.Chains(a))
		fmt.Println("effects", sample.Effects(a))
		fmt.Println("in_a_match", sample.InAMatch(a))
		for _, b := range []uint8{0, 1, 127, 128, 254} {
			fmt.Println("precedence", sample.Precedence(a, b))
			fmt.Println("with_bits", sample.WithBits(uint32(a), b))
			fmt.Println("counts", sample.Counts(uint32(a), uint64(b)*77))
			fmt.Println("compound", sample.Compound(b, a&383))
		}
		fmt.Println("of_references", sample.OfReferences(a, []uint16{1, 40_000, 65_535}))
		fmt.Println("target_from_the_type", sample.TargetFromTheType(uint32(a)))
	}
	fmt.Println("of_literals", sample.OfLiterals(6))
	values := []uint8{1, 2, 4}
	fmt.Println("indexes", sample.Indexes(values, 0), sample.Indexes(values, 2))
	fmt.Println("lengths", sample.Lengths("é", nil), sample.Lengths("", []uint8{1, 2, 3}))
	fmt.Println("typed_later", sample.TypedLater([]uint32{1000, 257, 70_000}, -9))
}
