package sample

import "fmt"

func Traced[T any](call uint16, value T) T {
	fmt.Println("  call", call, value)
	return value
}
