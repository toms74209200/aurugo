package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	cases := []struct {
		name string
		run  func()
	}{
		{"by_text", sample.ByText},
		{"by_character", sample.ByCharacter},
		{"by_set", sample.BySet},
		{"by_closure", sample.ByClosure},
		{"by_function", sample.ByFunction},
		{"of_other_places", sample.OfOtherPlaces},
		{"chosen", sample.Chosen},
		{"taken_apart", sample.TakenApart},
		{"without_a_value", sample.WithoutAValue},
		{"in_order", sample.InOrder},
		{"counted", sample.Counted},
		{"panicking", sample.Panicking},
		{"panicking_from_the_end", sample.PanickingFromTheEnd},
	}
	for _, called := range cases {
		fmt.Println(called.name)
		attempt(called.run)
	}
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println("panics:", message)
		}
	}()
	run()
}
