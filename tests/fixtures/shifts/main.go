package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func attempt(what string, calculate func() any) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("%s panics: %v\n", what, message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	for _, count := range []int8{-128, -1, 0, 1, 6, 7, 8, 9, 15, 16, 31, 32, 63, 64, 65, 127} {
		for _, a := range []int8{math.MinInt8, -77, -1, 0, 1, 90, math.MaxInt8} {
			attempt("left_of_i8", func() any { return sample.LeftOfI8(a, uint32(count)) })
			attempt("right_of_i8", func() any { return sample.RightOfI8(a, int64(count)) })
			attempt("left_of_u8", func() any { return sample.LeftOfU8(uint8(a), count) })
			attempt("right_of_u16", func() any { return sample.RightOfU16(uint16(a), int(count)) })
			attempt("left_of_i32", func() any { return sample.LeftOfI32(int32(a), int32(count)) })
			attempt("right_of_i64", func() any { return sample.RightOfI64(int64(a), uint8(count)) })
			attempt("left_of_u64", func() any { return sample.LeftOfU64(uint64(a), uint(count)) })
			attempt("left_of_usize", func() any { return sample.LeftOfUsize(uint(a), uint64(count)) })
			attempt("right_of_isize", func() any { return sample.RightOfIsize(int(a), int16(count)) })
		}
	}
	for _, a := range []uint8{0, 1, 3, 200, 255} {
		for _, b := range []int16{math.MinInt16, -9, 0, 5, math.MaxInt16} {
			attempt("literal_counts", func() any { return sample.LiteralCounts(a, b) })
		}
		for _, b := range []int32{-1, 0, 1, 3, 8} {
			attempt("compound", func() any { return sample.Compound(a, b) })
		}
		attempt("too_large", func() any { return sample.TooLarge(a) })
		attempt("far_too_large", func() any { return sample.FarTooLarge(a) })
		attempt("negative_count", func() any { return sample.NegativeCount(a) })
	}
	for _, count := range []uint32{0, 5, 63, 64} {
		attempt("literal_values", func() any { return sample.LiteralValues(count) })
	}
	for _, a := range []uint8{0, 5, 8, 255} {
		attempt("masks", func() any { return sample.Masks(a) })
		attempt("conditions", func() any { return sample.Conditions(a) })
		attempt("quotients", func() any { return sample.Quotients(a) })
	}
	attempt("unsigned_limits", func() any { return sample.UnsignedLimits() })
	attempt("signed_limits", func() any { return sample.SignedLimits() })
	attempt("wide_signed_limits", func() any { return sample.WideSignedLimits() })
	attempt("casts_of_constants", func() any { return sample.CastsOfConstants() })
	attempt("sum_of_constants", func() any { return sample.SumOfConstants() })
	attempt("overflowing_sum", func() any { return sample.OverflowingSum() })
	attempt("overflowing_product", func() any { return sample.OverflowingProduct() })
	attempt("negated_limit", func() any { return sample.NegatedLimit() })
	attempt("shifted_twice", func() any { return sample.ShiftedTwice() })
	for _, a := range []uint32{0, 1, 3, 77, 4_000} {
		for _, b := range []uint32{0, 1, 6, 32, 90_000} {
			attempt("precedence", func() any { return sample.Precedence(a, b) })
			attempt("of_references", func() any { return sample.OfReferences(a, uint8(b)) })
			attempt("in_order", func() any { return sample.InOrder(a, b) })
			attempt("blocks", func() any { return sample.Blocks(a, b) })
		}
	}
	for _, a := range []int8{-128, -3, 5, 127} {
		for _, count := range []uint8{0, 1, 7, 8} {
			attempt("compound_signed", func() any { return sample.CompoundSigned(a, count) })
		}
	}
	for _, count := range []int16{-1, 0, 2, 8} {
		for index := range uint(2) {
			attempt("compound_places", func() any {
				mask := sample.Mask{Bits: []uint8{9, 1}, Count: count}
				changed := sample.CompoundPlaces(mask, index)
				return fmt.Sprint(changed.Bits[0], changed.Bits[1], changed.Count)
			})
		}
		attempt("shift", func() any {
			mask := sample.Mask{Count: count}
			return mask.Shift(15)
		})
	}
	for count := range uint(3) {
		attempt("index", func() any { return sample.Index([]uint8{3, 5, 9, 17, 33}, count) })
	}
	repeated := []uint16{60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000}
	for _, values := range [][]uint16{{1, 2, 3, 4}, {60_000, 50_000, 40_000}, repeated, {}} {
		attempt("typed_later", func() any { return sample.TypedLater(values) })
	}
}
