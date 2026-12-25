package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	values := []int32{1, 2, 3, 4, 5}
	for _, value := range sample.Traced(values) {
		fmt.Println(value)
	}
	fmt.Println(orMinus(sample.FirstAbove(values, 5)))
	fmt.Println(orMinus(sample.FirstAbove(values, 6)))
	one, two, none := sample.Some[int32](1), sample.Some[int32](2), sample.None[int32]()
	fmt.Println(orMinus(sample.Total([]sample.Option[int32]{one, two})))
	fmt.Println(orMinus(sample.Total([]sample.Option[int32]{one, none, two})))
	fmt.Println(orMinus(sample.Flattened([]sample.Option[int32]{one, none})))
	fmt.Println(orMinus(sample.Flattened([]sample.Option[int32]{none, one})))
	fmt.Println(orMinus(sample.Flattened(nil)))
	fmt.Println(sample.Labels(values, []int32{1, 2, 5, 3}))
	fmt.Println(sample.Patterns([]sample.Tuple2[int32, uint8]{
		{Field0: 1, Field1: 1}, {Field0: 2, Field1: 2}, {Field0: 3, Field1: 3},
	}))
	fmt.Println(sample.SumBesideChanges(values))
	fmt.Println(sample.NextBesideChanges(values))
	fmt.Println(sample.CollectBesideChanges(values))
	fmt.Println(sample.IndexBesideChanges(values))
	fmt.Println(sample.Types([]uint8{1, 2, 255}))
	fmt.Println(sample.Used(1))
	basket := sample.BasketNew(3)
	fmt.Println(basket.Total(), basket.Doubled())
	fmt.Println(len(basket.IntoPrices()))
	attempt(func() any { return sample.SmallSum([]int8{-100, -28, 127}) })
	attempt(func() any { return sample.SmallSum([]int8{-100, -29, 127}) })
	attempt(func() any { return sample.SmallSum([]int8{100, 27, 1, 5}) })
	attempt(func() any { return sample.Checked([]uint8{1, 2, 253}) })
	attempt(func() any { return sample.Checked([]uint8{1, 2, 254}) })
	attempt(func() any { return sample.Checked([]uint8{1, 0, 254}) })
}

func orMinus(option sample.Option[int32]) int32 {
	if value, ok := option.Get(); ok {
		return value
	}
	return -1
}

func attempt(calculate func() any) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println("panics:", message)
		}
	}()
	fmt.Println(calculate())
}
