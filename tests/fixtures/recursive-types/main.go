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
		{"exprs", sample.Exprs},
		{"lists", sample.Lists},
		{"trees", sample.Trees},
		{"folders", sample.Folders},
		{"blocks", sample.Blocks},
		{"scopes", sample.Scopes},
	}
	for a := range int32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
	fmt.Println("deep", sample.Deep(100_000))
}
