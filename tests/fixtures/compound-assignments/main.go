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

func number[T int8 | uint16](calculate func() T) func() string {
	return func() string { return fmt.Sprint(calculate()) }
}

func option(calculate func() sample.Option[int8]) func() string {
	return func() string {
		if value, some := calculate().Get(); some {
			return fmt.Sprintf("Some(%d)", value)
		}
		return "None"
	}
}

func main() {
	bytes := []int8{-128, -127, -100, -64, -7, -3, -2, -1, 0, 1, 2, 3, 5, 8, 11, 63, 64, 100, 126, 127}
	for _, a := range bytes {
		attempt("by_literals", number(func() int8 { return sample.ByLiterals(a) }))
		attempt("never_read", number(func() int8 { return sample.NeverRead(a) }))
		attempt("option_first", option(func() sample.Option[int8] { return sample.OptionFirst(a, sample.None[int8]()) }))
		for _, b := range bytes {
			attempt("added", number(func() int8 { return sample.Added(a, b) }))
			attempt("subtracted", number(func() int8 { return sample.Subtracted(a, b) }))
			attempt("multiplied", number(func() int8 { return sample.Multiplied(a, b) }))
			attempt("divided", number(func() int8 { return sample.Divided(a, b) }))
			attempt("remainder", number(func() int8 { return sample.Remainder(a, b) }))
			attempt("value_first", number(func() int8 { return sample.ValueFirst(a, b) }))
			attempt("option_first", option(func() sample.Option[int8] { return sample.OptionFirst(a, sample.Some(b)) }))
			for _, c := range []int8{-5, 0, 1, 2, 60} {
				total := sample.Total{Last: sample.None[sample.Entry](), Sum: c, Limit: sample.Limit{Most: b}}
				entry := sample.Entry{Total: sample.NewBox(total), Number: a}
				attempt("in_fields", func() string {
					entry := sample.InFields(entry, sample.Some(c))
					total := entry.Total.Get()
					_, some := total.Last.Get()
					return fmt.Sprintf("(%d, %d, %d, %t)", entry.Number, total.Sum, total.Limit.Most, some)
				})
				attempt("of_a_reference", number(func() int8 { return sample.OfAReference(b, entry) }))
			}
		}
	}
	for _, a := range []uint16{0, 35, 36, 65_000} {
		attempt("typed_later", number(func() uint16 { return sample.TypedLater(a) }))
	}
}
