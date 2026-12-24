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
		{"of_a_struct", sample.OfAStruct},
		{"of_an_enum", sample.OfAnEnum},
		{"of_bounds", sample.OfBounds},
		{"first_by_value", sample.FirstByValue},
		{"first_by_change", sample.FirstByChange},
		{"first_in_scope", sample.FirstInScope},
		{"of_instances", sample.OfInstances},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
