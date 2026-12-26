package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	cases := []struct {
		name string
		run  func(uint, uint)
	}{
		{"sorted", sample.Sorted},
		{"converted", sample.Converted},
		{"with_a_type", sample.WithAType},
		{"owners_after_changes_of_length", sample.OwnersAfterChangesOfLength},
		{"borrowed_again", sample.BorrowedAgain},
		{"shorter_each_time", sample.ShorterEachTime},
		{"elements", sample.Elements},
		{"kinds_of_elements", sample.KindsOfElements},
		{"without_size", sample.WithoutSize},
		{"read", sample.Read},
		{"clones", sample.Clones},
		{"generic", sample.Generic},
		{"by_traits", sample.ByTraits},
		{"in_closures", sample.InClosures},
		{"in_order", sample.InOrder},
		{"copies_before_changes", sample.CopiesBeforeChanges},
		{"in_patterns", sample.InPatterns},
		{"inside_others", sample.InsideOthers},
		{"chosen", sample.Chosen},
		{"temporary", sample.Temporary},
	}
	ends := []uint{0, 1, 2, 3, 4, 5, ^uint(0) - 1, ^uint(0)}
	for _, called := range cases {
		for _, start := range ends {
			for _, end := range ends {
				fmt.Println(called.name, start, end)
				attempt(func() { called.run(start, end) })
			}
		}
	}
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println("panics:", textOfRust(fmt.Sprint(message)))
		}
	}()
	run()
}

func textOfRust(text string) string {
	var index, length uint
	if _, err := fmt.Sscanf(text, "runtime error: index out of range [%d] with length %d", &index, &length); err == nil {
		return fmt.Sprintf("index out of bounds: the len is %d but the index is %d", length, index)
	}
	if _, err := fmt.Sscanf(text, "runtime error: slice bounds out of range [%d:%d]", &index, &length); err == nil {
		return fmt.Sprintf("range start index %d out of range for slice of length %d", index, length)
	}
	return text
}
