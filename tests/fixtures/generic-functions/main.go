package main

import (
	"fmt"
	"math"
	"slices"

	"fixture/sample"
)

func show(token sample.Token) string {
	switch token := token.(type) {
	case sample.TokenWord:
		return "word " + token.Field0
	case sample.TokenNumbers:
		return fmt.Sprint("numbers ", len(token.Field0))
	default:
		return "end"
	}
}

func attempt[T any](calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println("stops")
		}
	}()
	fmt.Println(calculate())
}

func equal[T comparable](a, b T) bool { return a == b }

func itself[T any](value T) T { return value }

func atLimits[T comparable](values []T, calculations []func(a, b T) T, orders []func(a, b T) []bool, changed func(values []T, by T) []T) {
	for _, a := range values {
		for _, b := range values {
			for _, calculate := range calculations {
				attempt(func() T { return calculate(a, b) })
			}
		}
	}
	for _, a := range values {
		for _, b := range values {
			equalities := [][]bool{
				sample.Equality(a, b, equal),
				sample.PartialEquality(a, b, equal),
				sample.EqualityOfKeys(a, b),
			}
			for _, order := range orders {
				fmt.Println(digits(order(a, b)))
			}
			for _, found := range equalities {
				fmt.Println(digits(found))
			}
			attempt(func() T { return changed([]T{a, b}, b)[0] })
		}
	}
}

func digits(found []bool) string {
	digits := ""
	for _, holds := range found {
		if holds {
			digits += "1"
		} else {
			digits += "0"
		}
	}
	return digits
}

func calculations[T int8 | uint8 | int64 | uint]() []func(a, b T) T {
	return []func(a, b T) T{
		sample.Added[T],
		sample.AddedInPlace[T],
		sample.Subtracted[T],
		sample.SubtractedInPlace[T],
		sample.Multiplied[T],
		sample.MultipliedInPlace[T],
		sample.Divided[T],
		sample.DividedInPlace[T],
		sample.Remaining[T],
		sample.RemainingInPlace[T],
		sample.Distance[T],
	}
}

func inEveryOrder[T int8 | uint8 | int64 | uint](values []T) {
	orders := []func(a, b T) []bool{sample.PartialOrder[T], sample.Order[T]}
	atLimits(values, calculations[T](), orders, sample.Changed[T])
}

func main() {
	fmt.Println(sample.Largest([]uint32{3, 9, 2}, 5))
	fmt.Println(sample.Largest([]string{"b", "c", "a"}, ""))
	for _, small := range [][]uint8{{}, {2}, {7, 200}} {
		for _, large := range [][]int64{{}, {-20, -4}} {
			fmt.Println(sample.LargestOfEach(small, large))
		}
	}
	fmt.Println(sample.Later("a", "b"), sample.Later("x", "b"))
	for _, first := range []bool{false, true} {
		fmt.Println(show(sample.EitherToken(first)))
		fmt.Println(sample.EitherNumber(first), len(sample.EitherVector(first)))
		fmt.Println(len(sample.FromTheResult(first)))
	}
	fmt.Println(sample.TotalOfBytes([]uint8{250, 5}), sample.TotalOfWords([]int64{250, 5}))
	fmt.Println(sample.Total([]uint8{1, 2}, 3))
	for _, bytes := range [][]uint8{{250, 5, 1}, {1}} {
		attempt(func() uint8 { return sample.TotalOfBytes(bytes) })
		attempt(func() uint8 { return sample.WithoutBytes(bytes[0], 9) })
	}
	fmt.Println(sample.WithoutBytes(9, 9))
	_, found := sample.Position([]string{"a", "b"}, "b", equal[string]).Get()
	fmt.Println(found)
	numbers := [][]uint8{{1}, {1, 2}}
	members := []sample.Member{{Name: "a", Scores: []uint8{3}}}
	tokens := []sample.Token{sample.TokenEnd{}, sample.TokenNumbers{Field0: []int32{4}}}
	words := []string{"b"}
	fmt.Println(sample.HasEach(numbers, members, tokens, words))
	others := []sample.Member{{Name: "a", Scores: []uint8{4}}}
	fmt.Println(sample.HasEach(numbers[:1], others, tokens[:1], nil))
	kept := sample.Kept(sample.Some[uint8](1), 2, itself)
	fmt.Println(len(kept) + len(sample.Kept(sample.None[string](), "a", itself)))
	fmt.Println(sample.CopiesAreApart([]sample.Member{{Name: "a", Scores: []uint8{1, 2}}}))
	fmt.Println(sample.Sizes(words) + sample.Sizes(nil))
	fmt.Println(sample.Size(map[int]int{1: 2, 2: 3}))
	for _, side := range []uint32{0, 1, 7} {
		for _, area := range sample.AreasOfEach(side) {
			fmt.Println(area)
		}
		fmt.Println(sample.Boxed(sample.Square{Side: side}).Doubled())
	}
	fmt.Println(sample.Boxed(sample.FlatLine).Area())
	fmt.Println(sample.Methods(sample.Member{Name: "a", Scores: []uint8{1}}) + sample.Methods(sample.Member{Name: "b"}))
	inEveryOrder([]int8{math.MinInt8, -127, -1, 0, 1, 2, math.MaxInt8})
	inEveryOrder([]uint8{0, 1, 2, 16, 254, math.MaxUint8})
	inEveryOrder([]int64{math.MinInt64, -1, 0, 3, math.MaxInt64})
	inEveryOrder([]uint{0, 1, 3, math.MaxUint})
	for _, value := range []int8{math.MinInt8, -127, 0, math.MaxInt8} {
		attempt(func() int8 { return sample.Negated(value) })
	}
	for _, value := range []int64{math.MinInt64, -7, math.MaxInt64} {
		attempt(func() int64 { return sample.Negated(value) })
	}
	for _, pair := range [][2]string{{"", "a"}, {"a", "a"}, {"b", "ab"}} {
		a, b := pair[0], pair[1]
		fmt.Println(slices.Contains(sample.PartialOrder(a, b)[:4], false), sample.Equality(a, b, equal)[0])
		fmt.Println(sample.Order(a, b)[0], sample.Order(a, b)[3])
	}
	fmt.Println(sample.NameOfAFlat())
	fmt.Println(sample.BoxedBoth(3).Area())
}
