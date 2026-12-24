package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	functions := []struct {
		name string
		call func(uint32) uint32
	}{
		{"areas", sample.Areas},
		{"changed_in_order", sample.ChangedInOrder},
		{"set_by_a_written_type", sample.SetByAWrittenType},
		{"passed", sample.Passed},
		{"ends", sample.Ends},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
