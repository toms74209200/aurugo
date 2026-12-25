package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, sum := range sample.Sums() {
		fmt.Println(sum)
	}
	lengths := sample.OnAShelf()
	fmt.Println(lengths.Field0, lengths.Field1)
	named := sample.ByName()
	fmt.Println(named.Field0, named.Field1)
	labelled := sample.Labelled[int8](-5, sample.Tag{Text: "label"})
	fmt.Println(labelled.Field0, labelled.Field1)
}
