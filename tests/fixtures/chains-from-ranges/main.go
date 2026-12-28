package main

import (
	"fixture/sample"
	"fmt"
	"math"
	"strings"
)

func main() {
	bytes := []uint8{0, 1, 3, 4, 127, 128, 252, 254, 255}
	signed := []int8{-128, -127, -2, 0, 3, 126, 127}
	for _, a := range bytes {
		for _, b := range bytes {
			sample.Small(a, b)
		}
	}
	for _, a := range signed {
		for _, b := range signed {
			sample.Signed(a, b)
		}
	}
	for _, a := range []uint64{3, math.MaxUint64 - 2, math.MaxUint64} {
		for _, b := range []int64{math.MinInt64, math.MinInt64 + 1, 0, math.MaxInt64 - 1, math.MaxInt64} {
			sample.Large(a, b, []int32{7, 8, 9})
		}
	}
	characters := []rune{0, 'a', 'd', 0xd7ff, 0xe000, 0xe002, 0x10fffe, 0x10ffff}
	for _, a := range characters {
		for _, b := range characters {
			sample.Characters(a, b)
		}
	}
	for order := range 256 {
		fronts := make([]bool, 8)
		for bit := range fronts {
			fronts[bit] = order>>bit&1 == 0
		}
		for _, ends := range [][2]uint8{{0, 5}, {250, 255}, {0, 0}, {255, 255}, {2, 1}} {
			sample.BothEnds(ends[0], ends[1], fronts)
		}
	}
	values := []int32{1, 2, 3, 4, 5}
	for length := range 6 {
		for _, ends := range [][2]int32{{0, 0}, {0, 3}, {-2, 3}, {2, 9}, {3, 1}} {
			sample.Zips(values[:length], ends[0], ends[1])
		}
		sample.Literals(uint64(length), length%2 == 0)
		pairs := []string{}
		for _, pair := range sample.Uses(values[:length], uint(length)) {
			pairs = append(pairs, fmt.Sprintf("(%d, %d)", pair.Field0, pair.Field1))
		}
		fmt.Printf("[%s]\n", strings.Join(pairs, ", "))
		repeated := make([]uint8, length)
		for index := range repeated {
			repeated[index] = 7
		}
		sample.Bounds(&repeated, uint8(length))
	}
}
