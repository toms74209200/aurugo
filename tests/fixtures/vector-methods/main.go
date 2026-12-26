package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	cases := []struct {
		name string
		run  func(uint)
	}{
		{"inserted", sample.Inserted},
		{"removed", sample.Removed},
		{"swap_removed", sample.SwapRemoved},
		{"swapped", sample.Swapped},
		{"truncated", sample.Truncated},
		{"appended", sample.Appended},
		{"extended", sample.Extended},
		{"retained", sample.Retained},
		{"retained_until_a_panic", sample.RetainedUntilAPanic},
		{"combined", sample.Combined},
		{"found", sample.Found},
		{"copied", sample.Copied},
		{"in_fields", sample.InFields},
		{"in_other_places", sample.InOtherPlaces},
		{"in_order_of_row", sample.InOrderOfRow},
		{"in_order_of_element", sample.InOrderOfElement},
		{"in_order_of_arguments", sample.InOrderOfArguments},
		{"reserved_without_a_size", sample.ReservedWithoutASize},
		{"reserved_for_a_parameter", sample.ReservedForAParameter},
		{"reserved_with_a_size", sample.ReservedWithASize},
		{"reserved_by_a_constant", sample.ReservedByAConstant},
	}
	for _, called := range cases {
		for _, at := range []uint{0, 1, 2, 3, 4, 9, ^uint(0) - 9} {
			fmt.Println(called.name, at)
			attempt(called.name, func() { called.run(at) })
		}
	}
}

func attempt(name string, run func()) {
	defer func() {
		if message := recover(); message != nil {
			text := fmt.Sprint(message)
			var index, length uint
			if _, err := fmt.Sscanf(text, "runtime error: index out of range [%d] with length %d", &index, &length); err == nil {
				text = fmt.Sprintf("index out of bounds: the len is %d but the index is %d", length, index)
			}
			if text == "runtime error: makeslice: cap out of range" && name != "reserved_for_a_parameter" {
				text = "capacity overflow"
			}
			fmt.Println("panics:", text)
		}
	}()
	run()
}
