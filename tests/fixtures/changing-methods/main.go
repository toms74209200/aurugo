package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func attempt[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	fmt.Println(what, calculate())
}

func shown(counters []sample.Counter) string {
	var texts []string
	for _, counter := range counters {
		texts = append(texts, fmt.Sprintf("%d%v", counter.Turns, counter.Seen))
	}
	return strings.Join(texts, " ")
}

func orderOfIndex(index uint, zero uint32) {
	defer func() {
		if problem := recover(); problem != nil {
			isIndex := strings.Contains(fmt.Sprint(problem), "index out of range")
			fmt.Println("order_of_index stops at the index:", isIndex)
		}
	}()
	fmt.Println("order_of_index", sample.OrderOfIndex(sample.RoomNew(1), index, zero))
}

func main() {
	functions := []struct {
		name string
		call func(uint32) uint32
	}{
		{"of_variable", sample.OfVariable},
		{"read_before", sample.ReadBefore},
		{"in_arguments", sample.InArguments},
		{"with_itself", sample.WithItself},
		{"order_of_places", sample.OrderOfPlaces},
		{"place_after_value", sample.PlaceAfterValue},
		{"in_conditions", sample.InConditions},
		{"in_match", sample.InMatch},
		{"lights", sample.Lights},
		{"shapes", sample.Shapes},
		{"chains", sample.Chains},
		{"chained", sample.Chained},
		{"returned", func(a uint32) uint32 {
			value, some := sample.Returned(a).Get()
			if !some {
				panic("None")
			}
			return value
		}},
		{"rooms", func(a uint32) uint32 { return sample.Rooms(a, uint(a)) }},
	}
	for _, a := range []uint32{0, 1, 2, 3, 7} {
		for _, function := range functions {
			attempt(function.name, func() uint32 { return function.call(a) })
		}
		attempt("copies", func() bool { return sample.Copies(a) })
		attempt("overwritten", func() bool { return sample.Overwritten(a) })
		attempt("of_parameter", func() string {
			return shown([]sample.Counter{sample.OfParameter(sample.CounterNew(a), a)})
		})
		attempt("of_elements", func() string { return shown(sample.OfElements(a, 1, 0)) })
		attempt("of_elements", func() string { return shown(sample.OfElements(a, uint(a), 1)) })
	}
	orderOfIndex(0, 1)
	orderOfIndex(1, 0)
	orderOfIndex(2, 1)
	orderOfIndex(2, 0)
}
