package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	values := []sample.Vec{
		{Clone: 0, Equal: []uint8{}},
		{Clone: 2, Equal: []uint8{1, 2}},
		{Clone: 2, Equal: []uint8{1, 3}},
	}
	for _, a := range values {
		fmt.Println("len", sample.Len(a))
		for _, b := range values {
			fmt.Println("is_same", sample.IsSame(a, b))
		}
	}
	for _, a := range []uint8{0, 7} {
		switch value := sample.New(a).(type) {
		case sample.HashMapNew:
			fmt.Println("new")
		case sample.HashMapEntry:
			fmt.Println("entry", value.Field0)
		}
	}
	for _, delete := range []uint{0, 1} {
		fmt.Println("append", sample.Append([]uint8{3, 4}, delete, 5))
	}
	for _, entries := range []map[uint8]uint8{{}, {1: 2}, {1: 1, 2: 2}} {
		fmt.Println("delete", sample.Delete(entries, 1))
	}
}
