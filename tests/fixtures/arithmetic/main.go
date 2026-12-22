package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

type integer interface {
	int | int8 | int16 | int32 | int64 | uint | uint8 | uint16 | uint32 | uint64
}

func show[T integer](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func showBinary[T integer](ty string, values []T, sum, difference, product, quotient, remainder func(a, b T) T) {
	for _, a := range values {
		for _, b := range values {
			show(fmt.Sprint(ty, " ", a, " + ", b), func() T { return sum(a, b) })
			show(fmt.Sprint(ty, " ", a, " - ", b), func() T { return difference(a, b) })
			show(fmt.Sprint(ty, " ", a, " * ", b), func() T { return product(a, b) })
			show(fmt.Sprint(ty, " ", a, " / ", b), func() T { return quotient(a, b) })
			show(fmt.Sprint(ty, " ", a, " % ", b), func() T { return remainder(a, b) })
		}
	}
}

func showSigned[T int | int8 | int16 | int32 | int64](ty string, min, max T, sum, difference, product, quotient, remainder func(a, b T) T, opposite func(a T) T) {
	values := []T{min, min + 1, min / 2, -7, -2, -1, 0, 1, 2, 3, 7, max / 2, max/2 + 1, max - 1, max}
	showBinary(ty, values, sum, difference, product, quotient, remainder)
	for _, a := range values {
		show(fmt.Sprint(ty, " -(", a, ")"), func() T { return opposite(a) })
	}
}

func showUnsigned[T uint | uint8 | uint16 | uint32 | uint64](ty string, root, max T, sum, difference, product, quotient, remainder func(a, b T) T) {
	values := []T{0, 1, 2, 3, 7, root - 1, root, root + 1, max / 2, max/2 + 1, max - 1, max}
	showBinary(ty, values, sum, difference, product, quotient, remainder)
}

func main() {
	showSigned("i8", math.MinInt8, math.MaxInt8, sample.SumI8, sample.DifferenceI8, sample.ProductI8, sample.QuotientI8, sample.RemainderI8, sample.OppositeI8)
	showSigned("i16", math.MinInt16, math.MaxInt16, sample.SumI16, sample.DifferenceI16, sample.ProductI16, sample.QuotientI16, sample.RemainderI16, sample.OppositeI16)
	showSigned("i32", math.MinInt32, math.MaxInt32, sample.SumI32, sample.DifferenceI32, sample.ProductI32, sample.QuotientI32, sample.RemainderI32, sample.OppositeI32)
	showSigned("i64", math.MinInt64, math.MaxInt64, sample.SumI64, sample.DifferenceI64, sample.ProductI64, sample.QuotientI64, sample.RemainderI64, sample.OppositeI64)
	showSigned("isize", math.MinInt, math.MaxInt, sample.SumIsize, sample.DifferenceIsize, sample.ProductIsize, sample.QuotientIsize, sample.RemainderIsize, sample.OppositeIsize)
	showUnsigned("u8", 1<<4, math.MaxUint8, sample.SumU8, sample.DifferenceU8, sample.ProductU8, sample.QuotientU8, sample.RemainderU8)
	showUnsigned("u16", 1<<8, math.MaxUint16, sample.SumU16, sample.DifferenceU16, sample.ProductU16, sample.QuotientU16, sample.RemainderU16)
	showUnsigned("u32", 1<<16, math.MaxUint32, sample.SumU32, sample.DifferenceU32, sample.ProductU32, sample.QuotientU32, sample.RemainderU32)
	showUnsigned("u64", 1<<32, math.MaxUint64, sample.SumU64, sample.DifferenceU64, sample.ProductU64, sample.QuotientU64, sample.RemainderU64)
	showUnsigned("usize", 1<<32, math.MaxUint, sample.SumUsize, sample.DifferenceUsize, sample.ProductUsize, sample.QuotientUsize, sample.RemainderUsize)
}
