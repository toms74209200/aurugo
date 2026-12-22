package sample

import "fmt"

func Traced[T any](call uint16, value T) T {
	fmt.Println("  call", call, value)
	return value
}

type fields[T any] struct{ Value T }

func (shown OptionSome[T]) String() string {
	return fmt.Sprintf("Some%v", fields[T]{shown.Value})
}

func (shown OptionNone[T]) String() string {
	return "None{}"
}

func (shown ResultOk[T, E]) String() string {
	return fmt.Sprintf("Ok%v", fields[T]{shown.Value})
}

func (shown ResultErr[T, E]) String() string {
	return fmt.Sprintf("Err%v", fields[E]{shown.Error})
}
