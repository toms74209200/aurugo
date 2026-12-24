package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

type (
	bytes  = sample.Tuple2[uint8, uint8]
	option = sample.Option[uint8]
	letter = sample.Tuple2[int32, rune]
	marked = sample.Tuple2[uint8, sample.Option[letter]]
	text   = sample.Tuple2[uint8, string]
	unit   = sample.Tuple2[struct{}, uint8]
	inside = sample.Tuple2[uint8, bytes]
)

func main() {
	fmt.Println("first", sample.First(bytes{1, 2}))
	fmt.Println("nested", sample.Nested(sample.Tuple2[bytes, uint8]{Field0: bytes{1, 2}, Field1: 3}, text{4, "five"}))
	fmt.Println("lets", sample.Lets(sample.Tuple4[uint8, uint8, uint8, uint8]{Field0: 9, Field1: 2, Field2: 3, Field3: 4}, sample.Tuple2[string, uint8]{Field0: "name", Field1: 5}))
	options := []option{sample.None[uint8](), sample.Some(uint8(1)), sample.Some(uint8(3)), sample.Some(uint8(4)), sample.Some(uint8(9)), sample.Some(uint8(10))}
	for a := range uint8(5) {
		for _, b := range options {
			fmt.Println("matched", sample.Matched(sample.Tuple2[uint8, option]{Field0: a, Field1: b}))
		}
	}
	entries := []sample.Entry{sample.EntryA{Field0: sample.Tuple2[uint8, bool]{Field0: 7, Field1: true}}, sample.EntryA{Field0: sample.Tuple2[uint8, bool]{Field0: 7, Field1: false}}, sample.EntryB{}}
	for _, entry := range entries {
		for _, option := range []sample.Option[text]{sample.None[text](), sample.Some(text{1, "a"}), sample.Some(text{0, "b"}), sample.Some(text{2, "b"})} {
			fmt.Println("in_enum", sample.InEnum(entry, option))
		}
	}
	fmt.Println("over", sample.Over([]text{{1, "one"}, {2, ""}}, []sample.Tuple2[bytes, uint8]{{Field0: bytes{1, 2}, Field1: 3}, {Field0: bytes{4, 5}, Field1: 6}}))
	fmt.Println("maps", sample.Maps(map[uint8]uint8{1: 2, 3: 4}, map[bytes]bytes{{1, 2}: {3, 4}, {5, 6}: {7, 8}}))
	fmt.Println("unknown", sample.Unknown())
	for _, pair := range []marked{{0, sample.None[letter]()}, {1, sample.Some(letter{5, 'b'})}, {1, sample.Some(letter{5, 'B'})}, {2, sample.None[letter]()}} {
		fmt.Println("in_struct", sample.InStruct(sample.Named{Pair: pair}))
	}
	for _, a := range []uint8{1, 2, 3} {
		for _, c := range []uint8{6, 7} {
			for _, option := range []sample.Option[bytes]{sample.None[bytes](), sample.Some(bytes{1, 5}), sample.Some(bytes{1, 6})} {
				fmt.Println("deep", sample.Deep(sample.Tuple2[inside, sample.Option[bytes]]{Field0: inside{a, bytes{c, 9}}, Field1: option}))
			}
		}
	}
	changed := sample.Changed(sample.Tuple2[uint8, []uint8]{Field0: 4, Field1: []uint8{1}})
	fmt.Println("changed", changed.Field0, strings.ReplaceAll(fmt.Sprint(changed.Field1), " ", ", "))
	fmt.Println("units", sample.Units([]unit{{struct{}{}, 1}, {struct{}{}, 2}}))
	generic := sample.Generic(sample.Tuple2[string, uint8]{Field0: "a", Field1: 2}, strings.Clone)
	fmt.Println("generic", generic.Field0, generic.Field1.Field0, generic.Field1.Field1)
}
