package sample

import (
	"fmt"
	"reflect"
	"strings"
)

func Traced[T any](call uint16, value T) T {
	fmt.Println("  call", call, Shown(value))
	return value
}

func Shown(value any) string {
	if named, ok := value.(fmt.Stringer); ok {
		return named.String()
	}
	of := reflect.ValueOf(value)
	switch of.Kind() {
	case reflect.Pointer:
		return Shown(of.Elem().Interface())
	case reflect.Struct:
		shown := make([]string, of.NumField())
		for index := range shown {
			shown[index] = Shown(of.Field(index).Interface())
		}
		return "{" + strings.Join(shown, " ") + "}"
	case reflect.Slice:
		shown := make([]string, of.Len())
		for index := range shown {
			shown[index] = Shown(of.Index(index).Interface())
		}
		return fmt.Sprint(shown)
	case reflect.Map:
		shown := reflect.MakeMap(reflect.MapOf(of.Type().Key(), reflect.TypeFor[string]()))
		for key, element := range of.Seq2() {
			shown.SetMapIndex(key, reflect.ValueOf(Shown(element.Interface())))
		}
		return fmt.Sprint(shown)
	default:
		return fmt.Sprint(value)
	}
}

type fields[T any] struct{ Value T }

func (shown Option[T]) String() string {
	if value, some := shown.Get(); some {
		return "Some" + Shown(fields[T]{value})
	}
	return "None{}"
}

func (shown Result[T, E]) String() string {
	value, err, ok := shown.Get()
	if ok {
		return "Ok" + Shown(fields[T]{value})
	}
	return "Err" + Shown(fields[E]{err})
}
