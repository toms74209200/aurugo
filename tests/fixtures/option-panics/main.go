package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func main() {
	none := sample.None[uint8]()
	for _, a := range []sample.Option[uint8]{none, sample.Some[uint8](2)} {
		attempt("value", func() string { return fmt.Sprint(sample.Value(a)) })
		attempt("expected", func() string { return fmt.Sprint(sample.Expected(a, "value")) })
		attempt("before", func() string { return fmt.Sprint(sample.Before(a, nil)) })
		attempt("unused", func() string {
			sample.Unused(a)
			return "returned"
		})
		for _, b := range []sample.Option[uint8]{none, sample.Some[uint8](100)} {
			attempt("in_order", func() string { return fmt.Sprint(sample.InOrder(a, b)) })
		}
		attempt("after", func() string { return fmt.Sprint(sample.After(a, 60)) })
	}
	texts := []string{
		"",
		"plain é 値",
		"\x00\t\r\n\u0007 \" ' \\ \u007f",
		"\u00a0\u00ad\u200b\ufeff\u2028",
		"e\u0301 \u0301 \U000e0001",
		"\U0001f600 \ue000 \U0010ffff",
		"\u20dd",
		"\u09be",
		"\u3164",
		"%d {}",
	}
	for _, text := range texts {
		err := sample.Err[uint8](text)
		attempt("text", func() string { return fmt.Sprint(sample.Text(err)) })
		attempt("owned", func() string { return fmt.Sprint(sample.Owned(err)) })
		attempt("borrowed", func() string { return fmt.Sprint(sample.Borrowed(err)) })
	}
	ok := sample.Ok[string, uint8](1)
	attempt("text", func() string { return fmt.Sprint(sample.Text(ok)) })
	attempt("owned", func() string { return fmt.Sprint(sample.Owned(ok)) })
	for _, r := range []sample.Result[bool, int64]{sample.Ok[int64](true), sample.Err[bool](int64(-5))} {
		attempt("number", func() string { return fmt.Sprint(sample.Number(r)) })
	}
	for _, r := range []sample.Result[string, bool]{sample.Ok[bool]("a"), sample.Err[string](true), sample.Err[string](false)} {
		attempt("truth", func() string { return sample.Truth(r) })
	}
	for _, r := range []sample.Result[uint8, struct{}]{sample.Ok[struct{}, uint8](1), sample.Err[uint8](struct{}{})} {
		attempt("unit", func() string { return fmt.Sprint(sample.Unit(r)) })
	}
	for index := range uint(2) {
		attempt("found", func() string { return fmt.Sprint(sample.Found([]string{"ab"}, index)) })
	}
}

func attempt(what string, calculate func() string) {
	defer func() {
		if message := recover(); message != nil {
			text := fmt.Sprint(message)
			if strings.Contains(text, "index out of range") {
				text = "index"
			}
			fmt.Printf("%s panics: %v\n", what, text)
		}
	}()
	fmt.Println(what, calculate())
}
