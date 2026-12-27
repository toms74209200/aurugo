package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for kind := range uint8(4) {
		attempt("size", func() string { return fmt.Sprint(sample.Size(sample.Made(kind))) })
	}
	for form := range uint8(7) {
		attempt("alone", func() string { return sample.Alone("é%d", form) })
	}
	for _, number := range []uint8{0, 1, 200, 201} {
		attempt("values", func() string { return fmt.Sprint(sample.Values(number)) })
	}
	attempt("in_loop", func() string { return fmt.Sprint(sample.InLoop([]uint8{1, 2, 0})) })
	attempt("in_loop", func() string { return fmt.Sprint(sample.InLoop([]uint8{1, 10, 0})) })
	for form := range uint8(10) {
		attempt("consumed", func() string { return fmt.Sprint(sample.Consumed(form, []uint8{9, 4, 0, 30})) })
	}
	for _, given := range [][3]uint{{1, 1, 3}, {1, 2, 0}, {1, 3, 0}, {3, 1, 0}, {1, 1, 65535}, {1, 1, 65536}} {
		attempt("before_print", func() string {
			sample.BeforePrint(uint8(given[0]), uint8(given[1]), given[2])
			return "returned"
		})
	}
	for _, a := range []uint8{2, 3} {
		attempt("before_panic", func() string {
			sample.BeforePanic(a)
			return "returned"
		})
	}
}

func attempt(what string, calculate func() string) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("%s panics: %v\n", what, message)
		}
	}()
	fmt.Println(what, calculate())
}
