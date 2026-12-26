package main

import (
	"fmt"
	"math"
	"slices"

	"fixture/sample"
)

var ofOne = []string{
	"abs", "signum", "fract", "recip", "to_degrees", "to_radians", "sqrt", "floor", "ceil", "trunc",
	"round", "round_ties_even", "next_down", "next_up",
}

var ofTwo = []string{
	"min", "max", "copysign", "div_euclid", "rem_euclid", "midpoint",
}

var kept = []string{"abs", "signum", "copysign", "next_down", "next_up"}

var bitsF64 = []uint64{
	0x0, 0x8000000000000000, 0x1, 0x8000000000000001, 0xfffffffffffff, 0x10000000000000,
	0x3fb999999999999a, 0x3fdfffffffffffff, 0x3fe0000000000000, 0xbfe0000000000000,
	0x3ff0000000000000, 0x3fefffffffffffff, 0x3ff8000000000000, 0x4004000000000000,
	0xc004000000000000, 0x4008000000000000, 0xc01c000000000000, 0x404ca5dc1a63c1f8,
	0x4330000000000001, 0x432fffffffffffff, 0x7e37e43c8800759c, 0x7fefffffffffffff,
	0xffefffffffffffff, 0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000000,
	0x7ff0000000000001, 0xfff8000000001234,
}

var fewBitsF64 = []uint64{
	0x0, 0x8000000000000000, 0x1, 0x3fb999999999999a, 0x3ff0000000000000, 0x3ff8000000000000,
	0xc004000000000000, 0x3ca0000000000001, 0x8010000000000000, 0x7fefffffffffffff,
	0xfff0000000000000, 0x7ff8000000000000,
}

var bitsF32 = []uint32{
	0x0, 0x80000000, 0x1, 0x80000001, 0x7fffff, 0x800000, 0x3dcccccd, 0x3effffff, 0x3f000000,
	0xbf000000, 0x3f800000, 0x3f7fffff, 0x3fc00000, 0x40200000, 0xc0200000, 0x40400000, 0xc0e00000,
	0x42652ee1, 0x4b000001, 0x4affffff, 0x7149f2ca, 0x7f7fffff, 0xff7fffff, 0x7f800000, 0xff800000,
	0x7fc00000, 0x7f800001, 0xffc01234,
}

var fewBitsF32 = []uint32{
	0x0, 0x80000000, 0x1, 0x3dcccccd, 0x3f800000, 0x3fc00000, 0xc0200000, 0x501502f9, 0x80800000,
	0xb5b33333, 0x35b33333, 0xbfc00000, 0x7f7fffff, 0xff800000, 0x7fc00000,
}

func attempt(what string, calculate func() string) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Printf("%s panics: %v\n", what, message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func shown(values ...float64) {
	for _, value := range values {
		fmt.Println(ofF64.shown("", value))
	}
}

type tested[F float32 | float64, B uint32 | uint64] struct {
	bits, few     []B
	from          func(B) F
	to            func(F) B
	kept          func(B) B
	classes       func(F) []bool
	ofOne, byPath func(string, F) F
	ofTwo         func(string, F, F) F
	mulAdd, clamp func(a, b, c F) F
	constants     func() []F
}

var ofF64 = tested[float64, uint64]{
	bitsF64, fewBitsF64, math.Float64frombits, math.Float64bits, sample.KeptF64, sample.ClassesF64,
	sample.OfOneF64, sample.OfOneByPathF64, sample.OfTwoF64, sample.MulAddF64, sample.ClampF64, sample.ConstantsF64,
}

var ofF32 = tested[float32, uint32]{
	bitsF32, fewBitsF32, math.Float32frombits, math.Float32bits, sample.KeptF32, sample.ClassesF32,
	sample.OfOneF32, sample.OfOneByPathF32, sample.OfTwoF32, sample.MulAddF32, sample.ClampF32, sample.ConstantsF32,
}

func (t tested[F, B]) shown(method string, value F) string {
	if value != value && !slices.Contains(kept, method) {
		return "NaN"
	}
	return fmt.Sprintf("%#x", t.to(value))
}

func (t tested[F, B]) show() {
	for _, a := range t.bits {
		fmt.Printf("%#x %#x [", a, t.kept(a))
		for index, holds := range t.classes(t.from(a)) {
			if index > 0 {
				fmt.Print(", ")
			}
			fmt.Print(holds)
		}
		fmt.Println("]")
		for _, method := range ofOne {
			fmt.Printf("%#x.%s() = %s\n", a, method, t.shown(method, t.ofOne(method, t.from(a))))
			fmt.Printf("%s(%#x) = %s\n", method, a, t.shown(method, t.byPath(method, t.from(a))))
		}
		for _, b := range t.bits {
			for _, method := range ofTwo {
				value := t.ofTwo(method, t.from(a), t.from(b))
				fmt.Printf("%#x.%s(%#x) = %s\n", a, method, b, t.shown(method, value))
			}
		}
	}
	for _, a := range t.few {
		for _, b := range t.few {
			for _, c := range t.few {
				value := t.mulAdd(t.from(a), t.from(b), t.from(c))
				fmt.Printf("%#x * %#x + %#x = %s\n", a, b, c, t.shown("mul_add", value))
				attempt("clamp", func() string {
					return t.shown("clamp", t.clamp(t.from(a), t.from(b), t.from(c)))
				})
			}
		}
	}
	for index, value := range t.constants() {
		fmt.Printf("constant %d = %#x\n", index, t.to(value))
	}
}

func main() {
	ofF64.show()
	sizes := sample.SizesF64()
	fmt.Printf("(%d, %d, %d, %d, %d, %d, %d)\n", sizes.Field0, sizes.Field1, sizes.Field2, sizes.Field3, sizes.Field4, sizes.Field5, sizes.Field6)
	ofF32.show()
	sizes = sample.SizesF32()
	fmt.Printf("(%d, %d, %d, %d, %d, %d, %d)\n", sizes.Field0, sizes.Field1, sizes.Field2, sizes.Field3, sizes.Field4, sizes.Field5, sizes.Field6)
	shown(sample.Converted(-128, 65535, math.MinInt32, math.MaxUint32, 0.1, true)...)
	shown(sample.Literals()...)
	fmt.Println(sample.ShownConstants())
	for _, a := range []float64{-7.75, math.Copysign(0, -1), 0.5, 2.5, 1e300, math.Inf(1), math.NaN()} {
		ball := sample.Ball{Radius: 1.25, Weight: new(float32(2.5))}
		single := float32(-0.75)
		shown(sample.Receivers(a, &single, ball)...)
		shown(sample.CalculatedConstants(a, single)...)
		compared := sample.ComparedConstants(a)
		fmt.Printf("(%v, %v, %v, %v, %v, %v)\n", compared.Field0, compared.Field1, compared.Field2, compared.Field3, compared.Field4, compared.Field5)
		shown(sample.InOrder(a), sample.Turned(a, a), sample.Norm([]float64{a, 2.0, 0.1}))
		passed := sample.Passed(a)
		root, _ := passed.Field0.Get()
		shown(root, passed.Field1, passed.Field2)
	}
}
