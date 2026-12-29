package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.Words("a b a c b b a")
	sample.Keys()
	sample.KeysBehindBoxes()
	sample.KeysInSharedStorage()
	sample.MadeAndRemoved()
	sample.Parts()
	sample.SharedStorage()
	found := map[uint8]uint32{1: 11}
	for range 5 {
		fmt.Println(sample.Found(&found, 1), found[1], found[2])
	}
	sample.Emptied()
	sample.Patterns()
	sample.Passed()
	sample.Closures(func(value *uint32) { *value *= 3 })
	sample.Exits()
	sample.Fields()
}
