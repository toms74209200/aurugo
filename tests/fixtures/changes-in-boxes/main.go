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
		{"references", sample.References},
		{"order", sample.Order},
		{"moved_while_changed", sample.MovedWhileChanged},
		{"closures", sample.Closures},
		{"places", sample.Places},
		{"states", sample.States},
	}
	for a := range int32(6) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
