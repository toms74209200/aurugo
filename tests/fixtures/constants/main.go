package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	fmt.Println("constants", sample.MaxSize, sample.Name, sample.PointLargest)
	fmt.Println("numbers", sample.Numbers())
	fmt.Println("values", sample.Values())
	fmt.Println("casts", sample.Casts())
	fmt.Println("floats", sample.Floats())
	fmt.Println("extremes", sample.Extremes())
	fmt.Println("bytes", sample.Bytes())
	for index := range uint(5) {
		mode := sample.ModeOf(index)
		fmt.Println("mode", sample.ModeNumber(mode), sample.OfMode(mode))
	}
	for _, number := range []int32{-42, -43, -50, math.MinInt32, -1, 0, 6, 7, 43, 42, 41} {
		fmt.Println("of_number", sample.OfNumber(number))
	}
	for _, text := range []string{"aurugo", "", "Aurugo"} {
		fmt.Println("of_text", sample.OfText(text))
	}
	for _, letter := range []rune{'a', 'w', 'x', 'y', 'z', '\U0010ffff', 'A'} {
		fmt.Println("of_letter", sample.OfLetter(letter))
	}
	for _, number := range []float64{0, math.Copysign(0, -1), math.Pi, 0.05, 0.1, 3, math.NaN()} {
		fmt.Println("of_float", sample.OfFloat(number))
	}
	some := sample.Some[int32]
	for _, option := range []sample.Option[int32]{some(42), some(6), some(7), some(5), sample.None[int32]()} {
		fmt.Println("of_option", sample.OfOption(option))
	}
	fmt.Println("changed_copies", sample.ChangedCopies())
	fmt.Println("changed_copies", sample.ChangedCopies())
	origin := sample.BorrowedOrigin()
	fmt.Println("borrowed_origin", origin.X, origin.IsLargest())
	fmt.Println("start", sample.Start().X, sample.Start().IsLargest())
	fmt.Println("size", sample.Wrapper[bool]{Value: true}.Size())
	fmt.Println("shadowed", sample.Shadowed())
	fmt.Println("counted_to", sample.CountedTo(3))
}
