package main

import (
	"fmt"
	"slices"

	"fixture/sample"
)

func main() {
	for _, lines := range [][]string{{"a=1", "b", "c=3"}, {"a=1", "b=x", ""}, {"", "a=1"}, {}} {
		if items, err, ok := sample.Items(lines).Get(); ok {
			last := uint8(0)
			if len(items) > 0 {
				last = items[len(items)-1].Count
			}
			fmt.Printf("%d items, last %d\n", len(items), last)
		} else {
			fmt.Println(sample.ErrorText(err))
		}
	}
	for _, text := range []string{"3, 9,4", "1,,2", "7"} {
		if number, err, ok := sample.Largest(text).Get(); ok {
			fmt.Println(number)
		} else {
			fmt.Println(sample.ErrorText(err))
		}
	}
	for _, text := range []string{"1 2 255", "1 256 x", "1 x 256", ""} {
		sample.Bytes(text)
	}
	for _, text := range []string{"1 2\n3 4", "1 2\n3 -4\n5", ""} {
		if grid, err, ok := sample.Grid(text).Get(); ok {
			fmt.Printf("%d rows, %d cells\n", len(grid), len(slices.Concat(grid...)))
		} else {
			fmt.Println(err)
		}
	}
	for _, limit := range []uint32{9, 3, 0} {
		_, some := sample.Options([]uint32{1, 2, 3, 4}, limit).Get()
		fmt.Println(some)
	}
	_, some := sample.Options(nil, 0).Get()
	fmt.Println(some)
	text := sample.Ok[uint8]("a")
	_, err, _ := sample.Owned([]sample.Result[string, uint8]{text, sample.Err[string](uint8(1)), sample.Err[string](uint8(2))}).Get()
	fmt.Println(err)
	for _, held := range [][]sample.Result[string, uint8]{{text}, {}} {
		texts, _, _ := sample.Owned(held).Get()
		fmt.Println(len(texts))
	}
	none := sample.None[uint8]()
	sample.Left([]sample.Option[uint8]{sample.Some[uint8](1), sample.Some[uint8](2), none, none, sample.Some[uint8](3), none, sample.Some[uint8](4)})
	sample.Endless(3)
	sample.Endless(9)
	for _, items := range [][]sample.Item{
		{{Name: "a", Count: 1}, {Name: "b", Count: 0}},
		{{Name: "a", Count: 1}, {Name: "", Count: 2}, {Name: "c", Count: 3}},
		{},
	} {
		if count, err, ok := sample.CheckAll(items).Get(); ok {
			fmt.Println(count)
		} else {
			fmt.Println(sample.ErrorText(err))
		}
	}
	number := func(value uint8) sample.Result[sample.Option[uint8], string] {
		return sample.Ok[string](sample.Some(value))
	}
	missing := sample.Ok[string](none)
	fails := sample.Err[sample.Option[uint8], string]
	sample.Nested([]sample.Result[sample.Option[uint8], string]{number(1), number(2)})
	sample.Nested([]sample.Result[sample.Option[uint8], string]{number(1), missing, fails("late")})
	sample.Nested([]sample.Result[sample.Option[uint8], string]{number(1), fails("early"), missing})
	sample.Nested(nil)
	totals := func(values []sample.Option[uint32], texts ...string) {
		if product, err, ok := sample.Totals(values, texts).Get(); ok {
			fmt.Println(product)
		} else {
			fmt.Println(err)
		}
	}
	two, three := sample.Some[uint32](2), sample.Some[uint32](3)
	totals([]sample.Option[uint32]{two, three}, "1.5", "2")
	totals([]sample.Option[uint32]{two, sample.None[uint32](), three}, "1.5", "x", "2")
	totals(nil)
	sample.Chained([]uint32{1, 2, 3, 4, 5, 6})
	sample.Chained([]uint32{6, 12})
}
