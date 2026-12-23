package main

import (
	"fmt"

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
}
