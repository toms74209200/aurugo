package main

import (
	"fmt"

	"fixture/sample"
)

func itself(value string) string { return value }

func main() {
	fmt.Println(sample.Calls())
	fmt.Println(sample.Total(sample.Square{Side: 3}, sample.Square{Side: 4}))
	repeated := sample.Repeated("a", int8(5), itself)
	fmt.Printf("[%d, %d, %d]\n", repeated[0], repeated[1], repeated[2])
	fmt.Println(sample.IsBetween(uint8(5), 2, 1))
}
