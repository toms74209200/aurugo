package main

import (
	"fmt"

	"fixture/sample"
)

func attempt(what string, calculate func() string) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func unit(calculate func()) func() string {
	return func() string {
		calculate()
		return "()"
	}
}

func number(calculate func() uint8) func() string {
	return func() string { return fmt.Sprint(calculate()) }
}

func option(calculate func() sample.Option[uint8]) func() string {
	return func() string {
		if value, some := calculate().Get(); some {
			return fmt.Sprintf("Some(%d)", value)
		}
		return "None"
	}
}

func pair(calculate func() sample.Pair) func() string {
	return func() string {
		pair := calculate()
		return fmt.Sprintf("(%d, %d)", pair.First, pair.Second)
	}
}

func main() {
	type byteOption = sample.Option[uint8]
	none := sample.None[uint8]()
	for _, a := range []uint8{0, 1, 2, 3, 4, 5, 9, 10, 127, 128, 255} {
		attempt("early", number(func() uint8 { return sample.Early(a) }))
		attempt("of_branches", number(func() uint8 { return sample.OfBranches(a) }))
		attempt("of_a_call", unit(func() { sample.OfACall(a) }))
		attempt("on_every_way", number(func() uint8 { return sample.OnEveryWay(sample.Ok[bool](a)) }))
		attempt("first_of", option(func() byteOption { return sample.FirstOf(none, sample.Some(a)) }))
		attempt("first_of", option(func() byteOption { return sample.FirstOf(sample.Some(a), none) }))
		attempt("in_a_field", pair(func() sample.Pair { return sample.InAField(a, none) }))
		for _, b := range []uint8{0, 1, 2, 5, 128} {
			attempt("at_least", unit(func() { sample.AtLeast(a, b) }))
			attempt("first_of", option(func() byteOption { return sample.FirstOf(sample.Some(a), sample.Some(b)) }))
			attempt("in_an_operand", number(func() uint8 { return sample.InAnOperand(a, b) }))
			attempt("before_other_code", number(func() uint8 { return sample.BeforeOtherCode(a, b) }))
			attempt("in_a_field", pair(func() sample.Pair { return sample.InAField(a, sample.Some(b)) }))
		}
	}
	attempt("first_of", option(func() byteOption { return sample.FirstOf(none, none) }))
	for _, a := range []bool{false, true} {
		attempt("on_every_way", number(func() uint8 { return sample.OnEveryWay(sample.Err[uint8](a)) }))
	}
}
