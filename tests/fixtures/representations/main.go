package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, value := range []sample.Tiny{sample.TinyA, sample.TinyB, sample.TinyC, sample.TinyD} {
		fmt.Println("Tiny", value.Numbers())
	}
	fmt.Println("known", sample.KnownTiny())
	for _, value := range []sample.Small{sample.SmallA, sample.SmallB, sample.SmallC, sample.SmallD} {
		fmt.Println("Small", value.Numbers())
	}
	fmt.Println("known", sample.KnownSmall())
	for _, value := range []sample.Short{sample.ShortA, sample.ShortB, sample.ShortC, sample.ShortD} {
		fmt.Println("Short", value.Numbers())
	}
	fmt.Println("known", sample.KnownShort())
	for _, value := range []sample.Wide{sample.WideA, sample.WideB, sample.WideC, sample.WideD} {
		fmt.Println("Wide", value.Numbers())
	}
	fmt.Println("known", sample.KnownWide())
	for _, value := range []sample.Plain{sample.PlainA, sample.PlainB, sample.PlainC, sample.PlainD} {
		fmt.Println("Plain", value.Numbers())
	}
	fmt.Println("known", sample.KnownPlain())
	for _, value := range []sample.Count{sample.CountA, sample.CountB, sample.CountC, sample.CountD} {
		fmt.Println("Count", value.Numbers())
	}
	fmt.Println("known", sample.KnownCount())
	for _, value := range []sample.Long{sample.LongA, sample.LongB, sample.LongC, sample.LongD} {
		fmt.Println("Long", value.Numbers())
	}
	fmt.Println("known", sample.KnownLong())
	for _, value := range []sample.Large{sample.LargeA, sample.LargeB, sample.LargeC, sample.LargeD} {
		fmt.Println("Large", value.Numbers())
	}
	fmt.Println("known", sample.KnownLarge())
	for _, value := range []sample.Offset{sample.OffsetA, sample.OffsetB, sample.OffsetC, sample.OffsetD} {
		fmt.Println("Offset", value.Numbers())
	}
	fmt.Println("known", sample.KnownOffset())
	for _, value := range []sample.Index{sample.IndexA, sample.IndexB, sample.IndexC, sample.IndexD} {
		fmt.Println("Index", value.Numbers())
	}
	fmt.Println("known", sample.KnownIndex())
	for _, value := range []sample.InOrder{sample.InOrderFirst, sample.InOrderSecond, sample.InOrderThird} {
		fmt.Println("in_order", sample.OrderOf(value))
	}
	for index := range uint(4) {
		small := sample.SmallOf(index)
		fmt.Println("calculated", sample.Calculated(small, sample.TinyA), sample.Calculated(small, sample.TinyB))
		fmt.Println("is_last", sample.IsLast(small, sample.SmallA))
	}
	fmt.Println("listed", sample.Listed([]uint8{7, 8}, sample.SmallA))
}
