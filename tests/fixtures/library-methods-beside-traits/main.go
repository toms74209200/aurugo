package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for a := range uint32(4) {
		fmt.Println("cloned_by_the_library", sample.ClonedByTheLibrary(a))
		fmt.Println("cloned_by_the_trait", sample.ClonedByTheTrait(a))
		fmt.Println("converted_by_the_library", sample.ConvertedByTheLibrary(a))
		fmt.Println("converted_by_the_trait", sample.ConvertedByTheTrait(a))
	}
}
