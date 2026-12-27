package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	values := []int32{1, 2, 3, 4, 1}
	leaf := func(name string, weight sample.Option[uint32]) sample.Tree {
		return sample.TreeNew(name, weight, nil)
	}
	none := sample.None[uint32]()
	trees := []sample.Tree{
		sample.TreeNew("a", sample.Some(uint32(1)), []sample.Tree{
			sample.TreeNew("b", none, []sample.Tree{leaf("c", sample.Some(uint32(3)))}),
			leaf("d", sample.Some(uint32(4))),
		}),
		leaf("e", none),
		sample.TreeNew("f", sample.Some(uint32(6)), []sample.Tree{leaf("g", none)}),
	}
	pairs := []sample.Tuple2[int32, bool]{
		{Field0: 1, Field1: true},
		{Field0: 2, Field1: true},
		{Field0: 3, Field1: false},
		{Field0: 4, Field1: true},
	}
	rows := [][]int32{{1, 2, 3}, {}, {4, 5}}
	sample.Filtered(values, "a1b22", trees)
	sample.Filtered(nil, "", nil)
	sample.StartedAndEnded(values, pairs)
	sample.Inspected(values)
	sample.LeftAfter(values, " ab b cd")
	sample.LeftAfter(values[:2], "12 3")
	sample.Flattened(rows, []sample.Option[int32]{sample.Some(int32(1)), sample.None[int32](), sample.Some(int32(5))}, "one tw  x")
	sample.Trees(trees)
	sample.Captured(rows, []int32{7, 8, 9, 10})
	sample.GivenInTurn(values)
	sample.EndedTwice(values, "xy")
	sample.AskedAfterTheEnd(values, "xy")
	sample.HeldByInner(rows, []uint8{1}, []uint8{1, 2, 3})
	sample.Divided(values, func(value int32) int32 {
		fmt.Println("divide by", value)
		return 12 / value
	})
}
