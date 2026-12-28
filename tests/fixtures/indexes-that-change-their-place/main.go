package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	cases := []struct {
		name  string
		kinds uint8
		run   func(uint8, uint, uint)
	}{
		{"read", 18, sample.Read},
		{"read_slices", 3, sample.ReadSlices},
		{"assigned", 7, sample.Assigned},
	}
	for _, test := range cases {
		for kind := range test.kinds {
			for _, place := range [][2]uint{{0, 0}, {0, 1}, {1, 1}, {0, 9}, {2, 0}} {
				fmt.Println(test.name, kind, place[0], place[1])
				attempt(func() { test.run(kind, place[0], place[1]) })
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
