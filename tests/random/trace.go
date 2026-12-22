package sample

import "fmt"

func Traced[T any](call uint16, value T) T {
	fmt.Println("  call", call, value)
	return value
}

type fields[T any] struct{ Value T }

func (shown Option[T]) String() string {
	if value, some := shown.Get(); some {
		return fmt.Sprintf("Some%v", fields[T]{value})
	}
	return "None{}"
}

func (shown Result[T, E]) String() string {
	value, err, ok := shown.Get()
	if ok {
		return fmt.Sprintf("Ok%v", fields[T]{value})
	}
	return fmt.Sprintf("Err%v", fields[E]{err})
}
