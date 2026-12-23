package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, a := range []string{"", "a", "é値"} {
		fmt.Printf("from_each_kind %s %s\n", a, quoted(sample.FromEachKind(a, a, a)))
	}
}

func quoted(texts []string) string {
	all := "["
	for i, text := range texts {
		if i > 0 {
			all += ", "
		}
		all += fmt.Sprintf("%q", text)
	}
	return all + "]"
}
