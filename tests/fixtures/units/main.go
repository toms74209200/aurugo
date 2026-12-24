package main

import (
	"fmt"

	"fixture/sample"
)

type unit = struct{}

func main() {
	sample.Nothing()
	sample.Declared()
	sample.Written(1)
	sample.Id(unit{})
	for _, a := range []uint8{0, 1, 2, 3, 100, 101} {
		fmt.Println("checked", sample.Matched(sample.Checked(a)))
		fmt.Println("both", sample.Matched(sample.Both(1, a)))
		fmt.Println("both", sample.Matched(sample.Both(a, 0)))
		_, some := sample.Present(a).Get()
		fmt.Println("present", some)
		fmt.Println("values", sample.Values(a).Field0)
		sample.Arms(a)
		sample.Returned(a)
		_, some = sample.Branches(a).Get()
		fmt.Println("branches", some)
		sample.Left(a)
		inOrder := sample.InOrder(a)
		fmt.Println("in_order", inOrder.Field0, inOrder.Field2)
		sample.LastError(a)
		marked := sample.NewMarked(a)
		marked.Run()
		sample.Passed(marked.Mark)
		fmt.Println("new_marked", marked.N)
	}
	for _, list := range [][]uint8{{}, {1, 2}, {1, 0, 101}, {101, 0}} {
		value, err, ok := sample.All(list).Get()
		if ok {
			fmt.Println("all", value)
			continue
		}
		switch err := err.(type) {
		case sample.FailureEmpty:
			fmt.Println("all empty")
		case sample.FailureLarge:
			fmt.Println("all large", err.Field0)
		}
	}
	fmt.Println("each", sample.Each([]unit{{}, {}}))
	for _, a := range []sample.Option[unit]{sample.Some(unit{}), sample.None[unit]()} {
		_, some := sample.TryUnit(a).Get()
		fmt.Println("try_unit", some)
	}
	deep, _, _ := sample.Deep(sample.Ok[sample.Failure](unit{})).Get()
	fmt.Println("deep", len(deep))
	_, _, ok := sample.Deep(sample.Err[unit](sample.Failure(sample.FailureEmpty{}))).Get()
	fmt.Println("deep", !ok)
	for _, a := range []sample.Option[unit]{sample.Some(unit{}), sample.None[unit]()} {
		for _, b := range []sample.Result[unit, uint8]{sample.Ok[uint8](unit{}), sample.Err[unit](uint8(1)), sample.Err[unit](uint8(2))} {
			same := sample.Same(a, b)
			fmt.Println("same", same.Field0, same.Field1)
		}
	}
	blocks := sample.BlocksWithVariables(3)
	fmt.Println("blocks_with_variables", blocks.Field0, blocks.Field1 == sample.Some(struct{}{}))
}
