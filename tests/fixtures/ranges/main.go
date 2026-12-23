package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

type integer interface {
	int | int8 | int16 | int32 | int64 | uint | uint8 | uint16 | uint32 | uint64
}

func attempt[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func show[T integer](option sample.Option[T]) string {
	if value, some := option.Get(); some {
		return fmt.Sprintf("Some(%d)", value)
	}
	return "None"
}

func parts(turns sample.Turns) string {
	return fmt.Sprintf("(%d, %s)", turns.Count, show(turns.Last))
}

func limits[T integer](
	name string, least, most T, excluded, included func(T, T) sample.Option[T],
) {
	for _, pair := range [][2]T{
		{least, least}, {least, least + 3}, {least + 3, least}, {0, 5}, {5, 5}, {5, 0},
		{most, most}, {most - 3, most}, {most, most - 3}, {most, least},
	} {
		attempt("excluded_"+name, func() string { return show(excluded(pair[0], pair[1])) })
		attempt("included_"+name, func() string { return show(included(pair[0], pair[1])) })
	}
}

func main() {
	limits[int8]("i8", math.MinInt8, math.MaxInt8, sample.ExcludedI8, sample.IncludedI8)
	limits[int16]("i16", math.MinInt16, math.MaxInt16, sample.ExcludedI16, sample.IncludedI16)
	limits[int32]("i32", math.MinInt32, math.MaxInt32, sample.ExcludedI32, sample.IncludedI32)
	limits[int64]("i64", math.MinInt64, math.MaxInt64, sample.ExcludedI64, sample.IncludedI64)
	limits[int]("isize", math.MinInt, math.MaxInt, sample.ExcludedIsize, sample.IncludedIsize)
	limits[uint8]("u8", 0, math.MaxUint8, sample.ExcludedU8, sample.IncludedU8)
	limits[uint16]("u16", 0, math.MaxUint16, sample.ExcludedU16, sample.IncludedU16)
	limits[uint32]("u32", 0, math.MaxUint32, sample.ExcludedU32, sample.IncludedU32)
	limits[uint64]("u64", 0, math.MaxUint64, sample.ExcludedU64, sample.IncludedU64)
	limits[uint]("usize", 0, math.MaxUint, sample.ExcludedUsize, sample.IncludedUsize)
	attempt("every_byte", func() string { return parts(sample.EveryByte()) })
	attempt("every_signed_byte", sample.EverySignedByte)
	attempt("negative_literals", sample.NegativeLiterals)
	for _, a := range []uint32{0, 1, 5, 6, 7, 8, 9, 10, 30, 97} {
		attempt("without_variable", func() uint32 { return sample.WithoutVariable(a) })
		attempt("first_divisor", func() uint32 { return sample.FirstDivisor(a) })
	}
	for _, text := range []string{"", "a", "loops"} {
		attempt("length_as_a_bound", func() uint { return sample.LengthAsABound(text) })
	}
	bytes := []uint8{0, 1, 2, 3, 7, 10, 20, 50, 51, 90, 100, 101, 128, 246, 254, 255}
	for _, a := range bytes {
		attempt("below", func() uint8 { return sample.Below(a) })
		attempt("variable_only_written", func() uint8 { return sample.VariableOnlyWritten(a) })
		attempt("shadowed_variable", func() uint8 { return sample.ShadowedVariable(a) })
		for _, b := range bytes {
			attempt("bounds_evaluated_once", func() string { return parts(sample.BoundsEvaluatedOnce(a, b)) })
			attempt("fields_as_bounds", func() uint8 { return sample.FieldsAsBounds(sample.Limits{First: a, Last: b}) })
			attempt("changed_variable", func() uint8 { return sample.ChangedVariable(a, b) })
			attempt("names_of_the_clause", func() uint8 { return sample.NamesOfTheClause(a, b, 8) })
			attempt("left_and_continued", func() uint8 { return sample.LeftAndContinued(a, b) })
			attempt("bounds_with_statements", func() string { return show(sample.BoundsWithStatements(a, b)) })
			attempt("bounds_that_stop", func() uint8 { return sample.BoundsThatStop(a, b) })
		}
	}
}
