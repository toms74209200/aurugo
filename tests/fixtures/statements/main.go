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

func plain[T any](calculate func() T) func() string {
	return func() string { return fmt.Sprint(calculate()) }
}

func main() {
	type byteOption = sample.Option[uint8]
	attempt("nothing", unit(sample.Nothing))
	for a := range uint8(21) {
		attempt("with_end", unit(func() { sample.WithEnd(a) }))
		attempt("without_else", plain(func() uint8 { return sample.WithoutElse(a) }))
		attempt("chosen", plain(func() uint8 { return sample.Chosen(a) }))
		attempt("scopes", plain(func() uint8 { return sample.Scopes(a) }))
		attempt("unused", plain(func() uint8 { return sample.Unused(a, "b") }))
		attempt("options", plain(func() bool { return sample.Options(sample.Some(sample.Some(a))) }))
		for b := range uint8(9) {
			attempt("at_least", unit(func() { sample.AtLeast(a, b) }))
			attempt("both", func() string {
				if value, some := sample.Both(a, b).Get(); some {
					return fmt.Sprintf("Some(%d)", value)
				}
				return "None"
			})
		}
	}
	attempt("unused", plain(func() uint8 { return sample.Unused(100, "b") }))
	attempt("options", plain(func() bool { return sample.Options(sample.Some(sample.None[uint8]())) }))
	attempt("options", plain(func() bool { return sample.Options(sample.None[byteOption]()) }))
	for _, a := range []sample.Result[uint8, string]{sample.Ok[string, uint8](0), sample.Ok[string, uint8](101), sample.Err[uint8]("a")} {
		for _, b := range []sample.Result[bool, string]{sample.Ok[string](true), sample.Err[bool]("b")} {
			attempt("first_error", func() string {
				value, err, ok := sample.FirstError(a, b).Get()
				if ok {
					return fmt.Sprintf("Ok(%d)", value)
				}
				return fmt.Sprintf("Err(%q)", err)
			})
		}
	}
}
