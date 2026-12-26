package main

import (
	"fmt"
	"math"
	"unicode"
	"unicode/utf8"

	"fixture/sample"
)

func showRanges(class string, largest rune, holds func(rune) bool) {
	before := false
	for c := rune(0); c <= largest; c++ {
		if !utf8.ValidRune(c) {
			continue
		}
		now := holds(c)
		if now != before {
			fmt.Printf("%s from %d: %v\n", class, c, now)
		}
		before = now
	}
}

func attempt(what string, calculate func() any) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("%s panics: %v\n", what, message)
		}
	}()
	fmt.Printf("%s = %v\n", what, calculate())
}

func main() {
	ofBoth := []string{
		"ascii", "ascii alphabetic", "ascii uppercase", "ascii lowercase", "ascii alphanumeric", "ascii digit",
		"ascii hexdigit", "ascii punctuation", "ascii graphic", "ascii whitespace", "ascii control",
	}
	ofCharacters := []string{
		"alphabetic", "numeric", "alphanumeric", "whitespace", "uppercase", "lowercase", "control",
		"k in any case", "digit",
	}
	for _, classes := range [][]string{ofBoth, ofCharacters} {
		for _, class := range classes {
			showRanges(class, unicode.MaxRune, func(c rune) bool { return sample.Holds(class, c) })
		}
	}
	for _, classes := range [][]string{ofBoth, {"k in any case"}} {
		for _, class := range classes {
			showRanges(class, math.MaxUint8, func(c rune) bool { return sample.HoldsForByte(class, uint8(c)) })
		}
	}
	lengths := [2]uint{}
	for c := rune(0); c <= unicode.MaxRune; c++ {
		if !utf8.ValidRune(c) {
			continue
		}
		changed := sample.Changed(c)
		if changed.Field0 != c || changed.Field1 != c {
			fmt.Println(c, changed.Field0, changed.Field1)
		}
		found := sample.Lengths(c)
		if now := [2]uint{found.Field0, found.Field1}; now != lengths {
			lengths = now
			fmt.Println(c, "takes", now[0], now[1])
		}
		if digit := sample.Digit(c, 36); digit != 99 {
			fmt.Println(c, "is", digit)
		}
	}
	for b := range 256 {
		changed := sample.ChangedByte(uint8(b))
		fmt.Println(b, changed.Field0, changed.Field1, sample.FromByte(uint8(b)))
	}
	for _, number := range []uint32{
		0, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0x10ffff, 0x110000,
		0x7fffffff, 0x80000000, 0x80000041, math.MaxUint32,
	} {
		fmt.Println(number, sample.NumberAgain(number))
	}
	for _, radix := range []uint32{0, 1, 2, 3, 8, 10, 11, 16, 35, 36, 37, math.MaxUint32} {
		for _, c := range "01279aAfzZ/:@[`{é" {
			attempt("digit", func() any { return sample.Digit(c, radix) })
			attempt("is_digit", func() any { return sample.IsDigit(c, radix) })
		}
		for _, number := range []uint32{0, 1, 9, 10, 35, 36, 37, math.MaxUint32} {
			attempt("from_digit", func() any { return sample.FromDigit(number, radix) })
		}
	}
	ends := []rune{0, 'a', 'b', 0xd7ff, 0xe000, 0xe001, 0x10fffe, unicode.MaxRune}
	for _, first := range ends {
		for _, last := range ends {
			counted := sample.Count(first, last)
			fmt.Println(counted.Field0, counted.Field1, counted.Field2, counted.Field3)
		}
	}
	sample.Loops()
	sample.Places()
	sample.Functions()
}
