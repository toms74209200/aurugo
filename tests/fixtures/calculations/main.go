package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func show[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	for _, a := range []int32{math.MinInt32, -17, -1, 0, 1, 5, math.MaxInt32} {
		for _, b := range []int32{math.MinInt32, -4, -1, 0, 3, math.MaxInt32} {
			for _, c := range []int32{-7, 0, 2, 9} {
				show(fmt.Sprintf("grouped_as_written %d %d %d", a, b, c), func() int32 { return sample.GroupedAsWritten(a, b, c) })
				show(fmt.Sprintf("grouped_by_precedence %d %d %d", a, b, c), func() int32 { return sample.GroupedByPrecedence(a, b, c) })
			}
			show(fmt.Sprintf("guarded %d %d", a, b), func() bool { return sample.Guarded(a, b) })
		}
	}
	for _, a := range []int16{math.MinInt16, -300, -7, -1, 0, 1, 5, math.MaxInt16} {
		for _, b := range []int16{math.MinInt16, -110, -3, 0, 3, 110, math.MaxInt16} {
			show(fmt.Sprintf("minus_before_product %d %d", a, b), func() int16 { return sample.MinusBeforeProduct(a, b) })
		}
	}
	for wide := math.MinInt8; wide <= math.MaxInt8; wide++ {
		a := int8(wide)
		show(fmt.Sprintf("minus_of_minus %d", a), func() int8 { return sample.MinusOfMinus(a) })
		show(fmt.Sprintf("divided_by_literals %d", a), func() int8 { return sample.DividedByLiterals(a) })
		show(fmt.Sprintf("half_of_half %d", a), func() int8 { return sample.HalfOfHalf(a) })
		show(fmt.Sprintf("quotient_of_minus_one %d", a), func() int8 { return sample.QuotientOfMinusOne(a) })
		show(fmt.Sprintf("remainder_of_minus_one %d", a), func() int8 { return sample.RemainderOfMinusOne(a) })
	}
	for _, a := range []uint8{0, 1, 7, 100, 127, 128, 200, 254, 255} {
		for _, b := range []uint8{0, 1, 5, 66, 67, 127, 128, 255} {
			show(fmt.Sprintf("compared %d %d", a, b), func() bool { return sample.Compared(a, b) })
			show(fmt.Sprintf("overflow_before_division %d %d", a, b), func() uint8 { return sample.OverflowBeforeDivision(a, b) })
		}
		show(fmt.Sprintf("unused_overflow %d", a), func() uint8 { return sample.UnusedOverflow(a) })
		show(fmt.Sprintf("overflow_in_an_argument %d", a), func() uint8 { return sample.OverflowInAnArgument(a) })
	}
	for _, a := range []uint64{0, 1, 72_057_594_037_927_935, 72_057_594_037_927_936, math.MaxUint64} {
		show(fmt.Sprintf("literals_of_the_other_type %d", a), func() bool { return sample.LiteralsOfTheOtherType(a) })
	}
	for _, a := range []int64{math.MinInt64, -3, 0, 658_812_288_346_769_700, 658_812_288_346_769_701} {
		show(fmt.Sprintf("literal_typed_later %d", a), func() int64 { return sample.LiteralTypedLater(a) })
	}
	for which := range uint8(8) {
		show(fmt.Sprintf("literals_only %d", which), func() int8 { return sample.LiteralsOnly(which) })
		show(fmt.Sprintf("overflow_of_literals %d", which), func() uint8 { return sample.OverflowOfLiterals(which) })
		show(fmt.Sprintf("overflow_of_signed_literals %d", which), func() int8 { return sample.OverflowOfSignedLiterals(which) })
	}
	for n := range uint32(15) {
		show(fmt.Sprintf("factorial %d", n), func() uint32 { return sample.Factorial(n) })
	}
	for _, pair := range [][2]uint{{0, 0}, {12, 18}, {math.MaxUint, 15}, {17, math.MaxUint}} {
		a, b := pair[0], pair[1]
		show(fmt.Sprintf("greatest_common_divisor %d %d", a, b), func() uint { return sample.GreatestCommonDivisor(a, b) })
	}
	for _, neg := range []int8{math.MinInt8, 0, 9} {
		show(fmt.Sprintf("named_as_helpers %d", neg), func() int8 { return sample.NamedAsHelpers(20, 6, 9, 4, 11, neg, 1) })
	}
}
