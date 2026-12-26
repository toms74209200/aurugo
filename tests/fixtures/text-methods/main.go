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
		{"boundaries", sample.Boundaries},
		{"removed_from_the_first", sample.RemovedFromTheFirst},
		{"removed_from_the_second", sample.RemovedFromTheSecond},
		{"removed_from_nothing", sample.RemovedFromNothing},
		{"inserted", sample.Inserted},
		{"inserted_into_nothing", sample.InsertedIntoNothing},
		{"inserted_texts", sample.InsertedTexts},
		{"truncated", sample.Truncated},
		{"truncated_by_one", sample.TruncatedByOne},
		{"popped", sample.Popped},
		{"repeated", sample.Repeated},
		{"repeated_too_often", sample.RepeatedTooOften},
		{"trimmed", sample.Trimmed},
		{"trimmed_of_every_character", sample.TrimmedOfEveryCharacter},
		{"copied", sample.Copied},
		{"as_bytes", sample.AsBytes},
		{"of_ascii", sample.OfAscii},
		{"in_other_places", sample.InOtherPlaces},
		{"in_order", sample.InOrder},
		{"in_order_of_element", sample.InOrderOfElement},
	}
	for _, called := range cases {
		for _, at := range []uint{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, ^uint(0)} {
			fmt.Println(called.name, at)
			attempt(func() { called.run(at) })
		}
	}
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			text := fmt.Sprint(message)
			var index, length uint
			if _, err := fmt.Sscanf(text, "runtime error: index out of range [%d] with length %d", &index, &length); err == nil {
				text = fmt.Sprintf("index out of bounds: the len is %d but the index is %d", length, index)
			}
			fmt.Println("panics:", text)
		}
	}()
	run()
}
