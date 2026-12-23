package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, shape := range []sample.X形{sample.X形X点{}, sample.Élan(7), sample.X四角(3, 4)} {
		fmt.Println("size", sample.X形Größe(shape))
		fmt.Println("is square", shape == sample.X四角(3, 4))
	}
	for _, number := range []uint8{0, 9} {
		fmt.Println("shadowed", sample.Shadowed(number))
		fmt.Println("kana", sample.Xがぎ(number))
		fmt.Println("both", sample.Both(number, 5))
		fmt.Println("syllable", sample.X한(number))
		fmt.Println("sharp s", sample.SSa(number))
		fmt.Println("hidden", sample.X数É(number))
		fmt.Println("multiple", sample.X最初の倍数([]uint8{4, 9, 6}, number+3))
		fmt.Println("in other order", sample.InOtherOrder(number, 4))
		fmt.Println("vowel", sample.X𖵨(number))
		fmt.Println("first", sample.FirstOf(number, 5))
		fmt.Println("larger", sample.X長い方(number, 5))
	}
}
