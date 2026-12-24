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
		{"changed_alone", sample.ChangedAlone},
		{"kept_in_a_vec", sample.KeptInAVec},
		{"passed_to_a_trait", sample.PassedToATrait},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
