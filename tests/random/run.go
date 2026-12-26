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
		attempt(function, 1, -1, true, "")
		attempt(function, 3, 2, false, "B")
		attempt(function, 100, -128, true, "a")
		attempt(function, 255, 127, false, "é")
		attempt(function, 1, 3, false, "ab")
		attempt(function, 50, -7, true, "値")
		attempt(function, 0, 0, true, "a")
		attempt(function, 129, 5, true, "")
	}
}

func attempt[T any](function function[T], a uint8, b int8, c bool, d string) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", withTextOfRust(stopped))
		}
	}()
	fmt.Printf("f%d %d %d %t %s\n", function.number, a, b, c, d)
	fmt.Println("=", sample.Shown(function.call(a, b, c, d)))
}

func withTextOfRust(stopped any) string {
	text := fmt.Sprint(stopped)
	var start, length uint
	if _, err := fmt.Sscanf(text, "runtime error: slice bounds out of range [%d:%d]", &start, &length); err == nil {
		return fmt.Sprintf("range start index %d out of range for slice of length %d", start, length)
	}
	return text
}

func main() {
	run()
}
