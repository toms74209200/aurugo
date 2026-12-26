package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	checkThatAppendingKeepsTheWhole()
	cases := []struct {
		name string
		run  func(uint, uint)
	}{
		{"whole", sample.Whole},
		{"from", sample.From},
		{"to", sample.To},
		{"through", sample.Through},
		{"between", sample.Between},
		{"between_through", sample.BetweenThrough},
		{"of_slice", sample.OfSlice},
		{"text_from", sample.TextFrom},
		{"text_to", sample.TextTo},
		{"text_through", sample.TextThrough},
		{"text_between", sample.TextBetween},
		{"text_between_through", sample.TextBetweenThrough},
		{"text_of_quotes", sample.TextOfQuotes},
		{"text_of_controls", sample.TextOfControls},
		{"nested", sample.Nested},
		{"of_types_without_size", sample.OfTypesWithoutSize},
		{"from_the_largest", sample.FromTheLargest},
		{"with_ends_known_later", sample.WithEndsKnownLater},
		{"as_receiver", sample.AsReceiver},
		{"compared", sample.Compared},
		{"as_argument", sample.AsArgument},
		{"in_order", sample.InOrder},
		{"in_order_of_checks", sample.InOrderOfChecks},
		{"in_order_of_checks_without_calls", sample.InOrderOfChecksWithoutCalls},
		{"beside_changes", sample.BesideChanges},
		{"walked", sample.Walked},
		{"shorter_each_time", sample.ShorterEachTime},
		{"chosen", sample.Chosen},
		{"in_fields", sample.InFields},
		{"in_boxes", sample.InBoxes},
		{"dereferenced", sample.Dereferenced},
		{"changed", sample.Changed},
		{"changed_inside", sample.ChangedInside},
		{"changed_in_order", sample.ChangedInOrder},
		{"changed_inside_in_order", sample.ChangedInsideInOrder},
		{"copied", sample.Copied},
		{"in_other_values", sample.InOtherValues},
		{"in_closures", sample.InClosures},
		{"unused", sample.Unused},
		{"before_a_block", sample.BeforeABlock},
	}
	ends := []uint{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, ^uint(0) - 1, ^uint(0)}
	for _, called := range cases {
		for _, start := range ends {
			for _, end := range ends {
				fmt.Println(called.name, start, end)
				attempt(func() { called.run(start, end) })
			}
		}
	}
}

func checkThatAppendingKeepsTheWhole() {
	values := []uint8{1, 2, 3}
	if _ = append(sample.Leading(values, 2), 9); values[2] != 3 {
		fmt.Println("appending to a part changes", values)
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
