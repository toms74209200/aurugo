package main

import (
	"fmt"

	"fixture/sample"
)

func found(key string) int64 {
	if value, ok := sample.Found(key).Get(); ok {
		return value
	}
	return -1
}

func main() {
	fmt.Println(len(sample.Pushed(3)), sample.Pushed(3)[0])
	fmt.Println(found("a"))
	fmt.Println(found("b"))
	fmt.Println(sample.Arguments(5))
	fmt.Println(sample.References(4))
	fmt.Println(sample.Closures(20))
}
