package main

import (
	"fmt"

	"fixture/sample"
)

func option[T any](a sample.Option[T]) string {
	if value, some := a.Get(); some {
		return fmt.Sprintf("Some(%v)", value)
	}
	return "None"
}

func main() {
	for _, a := range []uint8{0, 3} {
		fmt.Println("next", option(sample.Next(a)))
		fmt.Println("twice", sample.Twice(a))
		if value, err, ok := sample.Checked(a).Get(); ok {
			fmt.Printf("checked Ok(%d)\n", value)
		} else {
			fmt.Printf("checked Err(%q)\n", err)
		}
	}
	leaf := sample.Tree{Value: 5, Left: sample.NewBox(sample.None[sample.Tree]())}
	tree := sample.Tree{Value: 4, Left: sample.NewBox(sample.Some(leaf))}
	left, _ := tree.Left.Get().Get()
	fmt.Println("tree", tree.Value, left.Value)
	last := sample.ChainLink{Field0: 2, Field1: sample.ChainEnd{}}
	fmt.Println("length", sample.Length(sample.ChainLink{Field0: 1, Field1: last}))
	for _, index := range []uint{1, 2} {
		fmt.Println("before", option(sample.Before([]uint8{1, 9}, index)))
	}
}
