package main

import (
	"fmt"

	"fixture/sample"
)

func plain[T any](value T) string {
	return fmt.Sprintf("%#v", value)
}

func number[T uint8 | uint](value T) string {
	return fmt.Sprint(value)
}

func option[T any](inside func(T) string) func(sample.Option[T]) string {
	return func(value sample.Option[T]) string {
		switch value := value.(type) {
		case sample.OptionSome[T]:
			return "Some(" + inside(value.Value) + ")"
		case sample.OptionNone[T]:
			return "None"
		}
		return "no option"
	}
}

func result[T, E any](inside func(T) string, failure func(E) string) func(sample.Result[T, E]) string {
	return func(value sample.Result[T, E]) string {
		switch value := value.(type) {
		case sample.ResultOk[T, E]:
			return "Ok(" + inside(value.Value) + ")"
		case sample.ResultErr[T, E]:
			return "Err(" + failure(value.Error) + ")"
		}
		return "no result"
	}
}

func some[T any](value T) sample.Option[T] {
	return sample.OptionSome[T]{Value: value}
}

func none[T any]() sample.Option[T] {
	return sample.OptionNone[T]{}
}

func attempt[T any](what string, show func(T) string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", show(value))
}

func main() {
	type byteOption = sample.Option[uint8]
	bytes := option(number[uint8])
	bools := option(plain[bool])
	digits := result(number[uint8], plain[string])
	pairs := option(func(pair sample.Pair) string {
		return fmt.Sprintf("(%d, %d)", pair.First, pair.Second)
	})
	for _, a := range []uint8{0, 1, 2, 5, 9, 10, 11, 200} {
		attempt("digit", digits, func() sample.Result[uint8, string] { return sample.Digit(a) })
		attempt("in_result", result(plain[bool], plain[string]), func() sample.Result[bool, string] { return sample.InResult(a) })
		attempt("in_subject", digits, func() sample.Result[uint8, string] { return sample.InSubject(a) })
		attempt("of_block", result(number[uint8], number[uint8]), func() sample.Result[uint8, uint8] { return sample.OfBlock(a) })
		for _, b := range []uint8{0, 1, 2, 5, 9} {
			attempt("less", bytes, func() byteOption { return sample.Less(a, b) })
			attempt("in_let", bools, func() sample.Option[bool] { return sample.InLet(a, b) })
			attempt("in_operands", bytes, func() byteOption { return sample.InOperands(a, b) })
			attempt("in_condition", bytes, func() byteOption { return sample.InCondition(a, b) })
			attempt("after_and", bools, func() sample.Option[bool] { return sample.AfterAnd(a, b) })
			attempt("after_or", bools, func() sample.Option[bool] { return sample.AfterOr(a, b) })
			attempt("in_fields", pairs, func() sample.Option[sample.Pair] { return sample.InFields(a, b) })
			attempt("of_match", bytes, func() byteOption { return sample.OfMatch(a, some(b)) })
			for _, c := range []uint8{0, 1, 3} {
				attempt("in_arguments", bytes, func() byteOption { return sample.InArguments(a, b, c) })
			}
		}
		attempt("of_match", bytes, func() byteOption { return sample.OfMatch(a, none[uint8]()) })
	}
	attempt("nested", bytes, func() byteOption { return sample.Nested(3) })
	attempt("first", bytes, func() byteOption { return sample.First(none[sample.Pair]()) })
	attempt("first", bytes, func() byteOption { return sample.First(some(sample.Pair{First: 0, Second: 1})) })
	for _, a := range []sample.Option[byteOption]{none[byteOption](), some(none[uint8]()), some(some[uint8](0)), some(some[uint8](7))} {
		attempt("twice", bytes, func() byteOption { return sample.Twice(a) })
		attempt("once", bytes, func() byteOption { return sample.Once(a) })
		attempt("of_field", bytes, func() byteOption { return sample.OfField(sample.Holder{Inside: a}) })
	}
	for _, a := range []byteOption{none[uint8](), some[uint8](0), some[uint8](1)} {
		attempt("behind", bools, func() sample.Option[bool] { return sample.Behind(a) })
	}
	for _, a := range []bool{false, true} {
		attempt("of_literals", option(bytes), func() sample.Option[byteOption] { return sample.OfLiterals(a) })
	}
	type failed = sample.Result[uint8, sample.Option[bool]]
	for _, a := range []failed{
		sample.ResultOk[uint8, sample.Option[bool]]{Value: 0},
		sample.ResultOk[uint8, sample.Option[bool]]{Value: 1},
		sample.ResultErr[uint8, sample.Option[bool]]{Error: none[bool]()},
		sample.ResultErr[uint8, sample.Option[bool]]{Error: some(true)},
	} {
		attempt("error_of_option", result(plain[bool], bools), func() sample.Result[bool, sample.Option[bool]] { return sample.ErrorOfOption(a) })
	}
	for _, a := range []sample.Option[string]{none[string](), some(""), some("abc")} {
		attempt("text", option(number[uint]), func() sample.Option[uint] { return sample.Text(a) })
	}
}
