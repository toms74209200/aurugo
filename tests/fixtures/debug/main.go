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
	for _, block := range [][2]rune{{0, 0x500}, {0x2000, 0x2080}, {0x20d0, 0x2100}} {
		for start := block[0]; start < block[1]; start += 16 {
			text := ""
			for c := start; c < start+16; c++ {
				text += string(c)
			}
			sample.Text(text)
			for _, c := range text {
				sample.Character(c)
			}
		}
	}
	sample.Text("\U000e0001\ue000\U0010ffff\ufffd\ufeff\U0001f600\u3164\u09be")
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
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("panic: %v\n", message)
		}
	}()
	run()
}
