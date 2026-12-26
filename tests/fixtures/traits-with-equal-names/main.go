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
		{"of_copied_types", sample.OfCopiedTypes},
		{"of_types_in_a_path", sample.OfTypesInAPath},
		{"of_types_inside", sample.OfTypesInside},
		{"of_bounds_through_impls", sample.OfBoundsThroughImpls},
		{"of_impls_that_rust_rules_out", sample.OfImplsThatRustRulesOut},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
