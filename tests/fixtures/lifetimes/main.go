package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	words := []string{"a", "bcd"}
	for _, length := range sample.Lengths("a bcd", words) {
		fmt.Println(length)
	}
	for _, length := range sample.Lengths("", nil) {
		fmt.Println(length)
	}
}
