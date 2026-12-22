package main

import "fmt"

type function[T any] struct {
	number int
	call   func(uint8, int8, bool) T
}

func show[T any](functions []function[T]) {
	for _, function := range functions {
		attempt(function, 0, 1, false)
		attempt(function, 7, -2, true)
		attempt(function, 2, 0, true)
		attempt(function, 200, 100, false)
	}
}

func attempt[T any](function function[T], a uint8, b int8, c bool) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", stopped)
		}
	}()
	fmt.Printf("f%d %d %d %t\n", function.number, a, b, c)
	fmt.Println("=", function.call(a, b, c))
}

func main() {
	run()
}
