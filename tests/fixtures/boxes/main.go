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
		{"operators", sample.Operators},
		{"ratios", sample.Ratios},
		{"moves", sample.Moves},
		{"copies", sample.Copies},
		{"conversions", sample.Conversions},
		{"in_collections", sample.InCollections},
		{"defaults", sample.Defaults},
		{"known_later", sample.KnownLater},
	}
	for a := range int32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
		if value, problem, ok := sample.Question(a).Get(); ok {
			fmt.Println("question", *value)
		} else {
			fmt.Println("question", problem)
		}
	}
}
