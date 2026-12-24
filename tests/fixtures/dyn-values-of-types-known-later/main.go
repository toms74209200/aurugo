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
		{"behind_a_reference", sample.BehindAReference},
		{"by_reference", sample.ByReference},
		{"boxed", sample.Boxed},
		{"in_a_loop", sample.InALoop},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
