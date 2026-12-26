package main

import (
	"fmt"
	"math"

	"fixture/sample"
)

func main() {
	sample.Leaves()
	sizes := []float64{
		0.0, math.Copysign(0, -1), 1.0, 0.1, 1.5, 123456.789, 1e15, 9999999999999998.0, 1e16, 1.2345e17, 1e21, 1e300,
		1e-4, 9.999e-5, 1e-5, -1.5e-7, 5e-324, math.MaxFloat64, 0x1p-1022, math.NaN(), math.Inf(1),
		math.Inf(-1), 2.9802322387695313e-8, 0.00001220703125,
	}
	for _, size := range sizes {
		sample.Double(size)
		sample.Single(float32(size))
	}
	characters()
	fmt.Println(sample.Text("\"'\u0301e\u0301ｶ\uff9e\u200d\U0010ffff"))
	sample.Types()
	sample.Maps()
	sample.Referred(&sample.Point{X: 4, Type: 0.25}, 6, 9)
	sample.Names(sample.KindMatch{Field0: 3})
	sample.Names(sample.KindLoop{Fn: 4})
	sample.InOrder(&[]uint8{})
	sample.TooWide(3)
	for which := range uint8(10) {
		attempt(func() { sample.Panics(which) })
	}
	attempt(func() { sample.TooWide(65536) })
	results := []sample.Result[rune, sample.Level]{
		sample.Ok[sample.Level]('a'), sample.Ok[sample.Level]('\''), sample.Err[rune](sample.LevelLow),
	}
	for _, wanted := range results {
		for which := range uint8(17) {
			attempt(func() { sample.Behind(which, wanted, wanted) })
		}
	}
}

func characters() {
	last := [2]string{}
	for c := range rune(0x110000) {
		if 0xd800 <= c && c < 0xe000 {
			continue
		}
		shown := [2]string{sample.Character(c), sample.Text(string(c))}
		for i, quote := range []string{"'", `"`} {
			switch shown[i] {
			case quote + string(c) + quote:
				shown[i] = "shown"
			case fmt.Sprintf(`%s\u{%x}%s`, quote, c, quote):
				shown[i] = "escaped"
			}
		}
		if shown != last {
			fmt.Printf("%x %s %s\n", c, shown[0], shown[1])
		}
		last = shown
	}
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("panic: %v\n", message)
		}
	}()
	run()
}
