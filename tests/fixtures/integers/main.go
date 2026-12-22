package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	fmt.Println("limits_i8", sample.LimitI8(false), sample.LimitI8(true))
	for _, a := range []int8{math.MinInt8, math.MinInt8 + 1, -1, 0, 1, math.MaxInt8 - 1, math.MaxInt8} {
		for _, b := range []int8{math.MinInt8, math.MinInt8 + 1, -1, 0, 1, math.MaxInt8 - 1, math.MaxInt8} {
			fmt.Println("i8", a, b, sample.ExceedsI8(a, b), sample.LargestI8(a, b))
		}
	}
	fmt.Println("limits_i16", sample.LimitI16(false), sample.LimitI16(true))
	for _, a := range []int16{math.MinInt16, math.MinInt16 + 1, -1, 0, 1, math.MaxInt16 - 1, math.MaxInt16} {
		for _, b := range []int16{math.MinInt16, math.MinInt16 + 1, -1, 0, 1, math.MaxInt16 - 1, math.MaxInt16} {
			fmt.Println("i16", a, b, sample.ExceedsI16(a, b), sample.LargestI16(a, b))
		}
	}
	fmt.Println("limits_i32", sample.LimitI32(false), sample.LimitI32(true))
	for _, a := range []int32{math.MinInt32, math.MinInt32 + 1, -1, 0, 1, math.MaxInt32 - 1, math.MaxInt32} {
		for _, b := range []int32{math.MinInt32, math.MinInt32 + 1, -1, 0, 1, math.MaxInt32 - 1, math.MaxInt32} {
			fmt.Println("i32", a, b, sample.ExceedsI32(a, b), sample.LargestI32(a, b))
		}
	}
	fmt.Println("limits_i64", sample.LimitI64(false), sample.LimitI64(true))
	for _, a := range []int64{math.MinInt64, math.MinInt64 + 1, -1, 0, 1, math.MaxInt64 - 1, math.MaxInt64} {
		for _, b := range []int64{math.MinInt64, math.MinInt64 + 1, -1, 0, 1, math.MaxInt64 - 1, math.MaxInt64} {
			fmt.Println("i64", a, b, sample.ExceedsI64(a, b), sample.LargestI64(a, b))
		}
	}
	fmt.Println("limits_isize", sample.LimitIsize(false), sample.LimitIsize(true))
	for _, a := range []int{math.MinInt, math.MinInt + 1, -1, 0, 1, math.MaxInt - 1, math.MaxInt} {
		for _, b := range []int{math.MinInt, math.MinInt + 1, -1, 0, 1, math.MaxInt - 1, math.MaxInt} {
			fmt.Println("isize", a, b, sample.ExceedsIsize(a, b), sample.LargestIsize(a, b))
		}
	}
	fmt.Println("limits_u8", sample.LimitU8(false), sample.LimitU8(true))
	for _, a := range []uint8{0, 1, math.MaxUint8 - 1, math.MaxUint8} {
		for _, b := range []uint8{0, 1, math.MaxUint8 - 1, math.MaxUint8} {
			fmt.Println("u8", a, b, sample.ExceedsU8(a, b), sample.LargestU8(a, b))
		}
	}
	fmt.Println("limits_u16", sample.LimitU16(false), sample.LimitU16(true))
	for _, a := range []uint16{0, 1, math.MaxUint16 - 1, math.MaxUint16} {
		for _, b := range []uint16{0, 1, math.MaxUint16 - 1, math.MaxUint16} {
			fmt.Println("u16", a, b, sample.ExceedsU16(a, b), sample.LargestU16(a, b))
		}
	}
	fmt.Println("limits_u32", sample.LimitU32(false), sample.LimitU32(true))
	for _, a := range []uint32{0, 1, math.MaxUint32 - 1, math.MaxUint32} {
		for _, b := range []uint32{0, 1, math.MaxUint32 - 1, math.MaxUint32} {
			fmt.Println("u32", a, b, sample.ExceedsU32(a, b), sample.LargestU32(a, b))
		}
	}
	fmt.Println("limits_u64", sample.LimitU64(false), sample.LimitU64(true))
	for _, a := range []uint64{0, 1, math.MaxUint64 - 1, math.MaxUint64} {
		for _, b := range []uint64{0, 1, math.MaxUint64 - 1, math.MaxUint64} {
			fmt.Println("u64", a, b, sample.ExceedsU64(a, b), sample.LargestU64(a, b))
		}
	}
	fmt.Println("limits_usize", sample.LimitUsize(false), sample.LimitUsize(true))
	for _, a := range []uint{0, 1, math.MaxUint - 1, math.MaxUint} {
		for _, b := range []uint{0, 1, math.MaxUint - 1, math.MaxUint} {
			fmt.Println("usize", a, b, sample.ExceedsUsize(a, b), sample.LargestUsize(a, b))
		}
	}
}
