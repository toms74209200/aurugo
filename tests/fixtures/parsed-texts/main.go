package main

import (
	"fmt"

	"fixture/sample"
)

func attempt(run func()) {
	defer func() {
		if stopped := recover(); stopped != nil {
			fmt.Println("stops:", stopped)
		}
	}()
	run()
}

func main() {
	for _, text := range append(sample.Texts(), sample.Limits()...) {
		sample.Integers(text)
		sample.Uses(text)
		attempt(func() { sample.Unwrapped(text) })
	}
	for _, text := range sample.TextsOfFloats() {
		sample.Floats(text)
		sample.TypesFromElsewhere(text)
		attempt(func() { sample.Expected(text) })
	}
	for _, zeros := range []uint{0, 1, 30, 400, 8_990, 9_010, 20_000, 100_001} {
		for _, exponent := range []string{"", "e5", "e-30", "e-400", "e-8990", "e+9010", "E-20000", "e100001", "e-100000"} {
			sample.LongFloats(zeros, exponent)
		}
	}
	sample.LongFloats(700_000, "e-700000")
	for _, text := range []string{"true", "false", "", "True", "TRUE", "true ", "1", "yes"} {
		sample.Bools(text)
		attempt(func() { sample.BoolExpected(text) })
	}
	for _, text := range []string{"", "1", "1,2,x,,-4", "128,-128,+5, 6"} {
		sample.Parts(text)
	}
	for _, text := range []string{"", "1", "1 2", "1 2.5 true", "-1 2.5 true", "1 2,5 true", "x y z", "1 2.5 no"} {
		sample.Settings(text)
	}
}
