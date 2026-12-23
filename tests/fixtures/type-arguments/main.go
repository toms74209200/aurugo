package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println(sample.Wrapping(101), sample.Wrapping(1))
	fmt.Println(sample.Lengths())
	fmt.Println(sample.Second(2))
	fmt.Println(sample.CountMissing())
	for _, value := range []uint8{9, 10} {
		if value, message, ok := sample.Parsed(value).Get(); ok {
			fmt.Println(value)
		} else {
			fmt.Println(message)
		}
	}
	fmt.Println(sample.Leaves())
}
