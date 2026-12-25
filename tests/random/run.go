package main

import (
	"fmt"

	"fixture/sample"
)

type function[T any] struct {
	number int
	call   func(uint8, int8, bool, string) T
}

func show[T any](functions []function[T]) {
	for _, function := range functions {
		attempt(function, 0, 1, false, "")
		attempt(function, 7, -2, true, "ab")
		attempt(function, 2, 0, true, "é")
		attempt(function, 200, 100, false, "a")
	}
}

func attempt[T any](function function[T], a uint8, b int8, c bool, d string) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", stopped)
		}
	}()
	fmt.Printf("f%d %d %d %t %s\n", function.number, a, b, c, d)
	fmt.Println("=", sample.Shown(function.call(a, b, c, d)))
}

func main() {
	run()
}
