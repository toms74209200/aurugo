package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	functions := []struct {
		name string
		call func(int32) string
	}{
		{"lookups", sample.Lookups},
		{"conversions", sample.Conversions},
	}
	for a := range int32(6) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
