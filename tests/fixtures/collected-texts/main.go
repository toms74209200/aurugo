package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, text := range []string{"the quick  fox", "", "é a\U00010348"} {
		line := sample.LineOf(text)
		fmt.Printf("%s / %s\n", line.Title, line.Initials)
		sample.OfChars(text)
	}
	fmt.Println(sample.OfParts([]string{"a\nb", " c\t", "", "d\r\ne"}, []string{"x", "", "yz"}))
	fmt.Println(sample.OfParts(nil, nil))
	for _, count := range []uint{0, 1, 5} {
		fmt.Println(sample.Repeated(count))
	}
	sample.Edges()
	sample.Asked([]rune("ab"), []rune("wxyzv"))
	sample.Asked(nil, []rune("w"))
	sample.Asked([]rune("a"), nil)
	for _, codes := range [][]uint8{{104, 105}, {104, 200, 105, 201, 106}, {33}, {}} {
		if text, err, ok := sample.Decoded(codes).Get(); ok {
			fmt.Println(text)
		} else {
			fmt.Println("error:", err)
		}
	}
	fmt.Println(sample.Extended("s", []rune("aé"), []string{"1b", "", "c2d"}))
	fmt.Println(sample.Extended("", nil, nil))
}
