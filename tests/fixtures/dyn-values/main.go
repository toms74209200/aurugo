package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	functions := []struct {
		name string
		call func(uint32) uint32
	}{
		{"areas", sample.Areas},
		{"pushed", sample.Pushed},
		{"copied", sample.Copied},
		{"replaced", sample.Replaced},
		{"made", func(a uint32) uint32 { return sample.Made(a).Doubled() }},
	}
	for a := range uint32(8) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
		fmt.Println("counted", sample.Counted(a, a+1))
		fmt.Println("elements", sample.Elements(a, uint(a%2)))
		values := []uint32{}
		for value := range a {
			values = append(values, value)
		}
		fmt.Println("nested", sample.Nested(values))
		fmt.Println("of_two", sample.OfTwo(a, 20))
		squares := []sample.Square{{Side: a}, {Side: a + 2}}
		for length := 1; length <= 2; length++ {
			made := sample.MadeOfCalls(a, squares[:length])
			fmt.Println("made_of_calls", made.Area())
		}
		if count, problem, ok := sample.Question(a).Get(); ok {
			fmt.Println("question", count)
		} else {
			fmt.Println("question", problem)
		}
		desk := sample.DeskNew(&sample.Tally{Total: a})
		desk.UseIt(a)
		fmt.Println("desk", desk.GetCounter().Count(), desk.Used)
		group := sample.Group{
			Shapes: []sample.Shape{sample.Made(a)},
			First:  sample.Some[sample.Shape](sample.Square{Side: a}),
		}
		fmt.Println("group", group.Area())
	}
}
