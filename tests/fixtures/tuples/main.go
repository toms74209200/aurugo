package main

import (
	"fmt"

	"fixture/sample"
)

type (
	numbers = sample.Tuple2[int32, int32]
	text    = sample.Tuple2[int32, string]
	list    = sample.Tuple2[int32, []int32]
	bytes   = sample.Tuple2[uint8, uint8]
	letter  = sample.Tuple2[int32, rune]
	inner   = sample.Tuple2[uint8, rune]
)

func sameNumber(a, b int32) bool {
	return a == b
}

func sameText(a, b string) bool {
	return a == b
}

func sameList(a, b []int32) bool {
	return fmt.Sprint(a) == fmt.Sprint(b)
}

func copyList(a []int32) []int32 {
	return append([]int32{}, a...)
}

func main() {
	for _, a := range []numbers{{Field0: 7, Field1: 2}, {Field0: -7, Field1: 2}, {Field0: 0, Field1: 5}} {
		fmt.Println("divided", sample.Divided(a.Field0, a.Field1))
		fmt.Println("sum_of", sample.SumOf(a))
		fmt.Println("copied", sample.Copied(a))
		fmt.Println("in_order", sample.InOrder(a.Field0))
		fmt.Println("length", sample.Length(sample.ShapeLine{Field0: a}))
		fmt.Println("with_unit", sample.WithUnit(struct{}{}).Field1)
	}
	fmt.Println("length", sample.Length(sample.ShapeDot{}))
	fmt.Println("single", sample.Single(3))
	nested := sample.Nested(2)
	fmt.Println("nested", nested.Field0.Field0, nested.Field0.Field1, string(nested.Field1.Field0), nested.Field1.Field1)
	fmt.Println("known_later", sample.KnownLater())
	fmt.Println("declared", sample.Declared())
	bytesAndList := sample.Tuple2[uint8, []int32]{Field0: 2, Field1: []int32{3}}
	fmt.Println("changed", sample.Changed(sample.Tuple2[int32, sample.Tuple2[uint8, []int32]]{Field0: 1, Field1: bytesAndList}))
	for i := range uint(2) {
		fmt.Println("elements", sample.Elements([]text{{Field0: 1, Field1: "a"}, {Field0: 2, Field1: "b"}}, i))
	}
	fmt.Println("moved", sample.Moved(sample.Tuple2[string, []uint8]{Field0: "a", Field1: []uint8{1, 2}}))

	texts := []text{{Field0: 1, Field1: "a"}, {Field0: 1, Field1: "b"}, {Field0: 2, Field1: "a"}}
	for _, a := range texts {
		for _, b := range texts {
			fmt.Println("same", sample.Same(a, b))
			fmt.Println("same_generic", sample.SameGeneric(a, b, sameNumber, sameText))
		}
	}
	lists := []list{{Field0: 1, Field1: nil}, {Field0: 1, Field1: []int32{2}}, {Field0: 2, Field1: []int32{2}}}
	for _, a := range lists {
		for _, b := range lists {
			fmt.Println("same_lists", sample.SameLists(a, b))
			fmt.Println("same_generic", sample.SameGeneric(a, b, sameNumber, sameList))
		}
	}
	for _, a := range []sample.Tuple2[uint8, inner]{{Field0: 1, Field1: inner{Field0: 2, Field1: 'c'}}, {Field0: 0, Field1: inner{Field0: 2, Field1: 'c'}}, {Field0: 1, Field1: inner{Field0: 3, Field1: 'c'}}, {Field0: 1, Field1: inner{Field0: 2, Field1: 'd'}}} {
		fmt.Println("different", sample.Different(a))
	}
	wrapped := sample.Wrapped([]int32{1}, 2, copyList)
	inside, _ := wrapped.Field1.Get()
	fmt.Println("wrapped", wrapped.Field0, inside)
	fmt.Println("swapped", sample.Swapped(sample.Tuple2[bool, string]{Field0: true, Field1: "b"}))

	counts := sample.Counted([]bytes{{Field0: 1, Field1: 2}, {Field0: 1, Field1: 0}, {Field0: 1, Field1: 2}})
	for _, key := range []bytes{{Field0: 1, Field1: 2}, {Field0: 1, Field1: 0}, {Field0: 2, Field1: 0}} {
		fmt.Println("counted", counts[key])
	}

	reading := sample.NewReading(4)
	changed := sample.ChangedCopy(reading)
	fmt.Println("reading", reading.At, reading.Names)
	fmt.Println("changed_copy", changed.Field0.At, changed.Field0.Names)
	fmt.Println("changed_copy", changed.Field1)

	for i := range uint(3) {
		if a, some := sample.Found([]letter{{Field0: 5, Field1: 'a'}, {Field0: 6, Field1: 'b'}}, i).Get(); some {
			fmt.Println("found", a.Field0, string(a.Field1))
		} else {
			fmt.Println("found none")
		}
	}
	checked, _, _ := sample.Checked(sample.Ok[string](numbers{Field0: 1, Field1: 2})).Get()
	fmt.Println("checked", checked)
	_, err, _ := sample.Checked(sample.Err[numbers]("e")).Get()
	fmt.Println("checked", err)
	fmt.Println("borrowed", sample.Borrowed("a", "b"))
	twelve := sample.Twelve()
	fmt.Println("twelve", twelve.Field0, twelve.Field11)
	totals := sample.Totals(4)
	fmt.Println("totals", totals.Field0.Field0, totals.Field1.Field0)
	fmt.Println("chained", sample.Chained())
	fmt.Println("across", sample.Across(sample.CornersOf(sample.Tuple2[uint8, uint8]{Field0: 3, Field1: 4})))
}
