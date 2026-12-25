package main

import (
	"fmt"
	"math"
	"runtime"

	"fixture/sample"
)

func attempt(what string, calculate func() any) {
	defer func() {
		switch message := recover().(type) {
		case nil:
		case runtime.Error:
			fmt.Println(what, "divides by zero")
		default:
			fmt.Printf("%s panics: %v\n", what, message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	methods := []string{"pow", "div_euclid", "rem_euclid", "min", "max", "clamp"}
	ofOne := []string{"abs", "signum"}
	for _, a := range []int8{math.MinInt8, math.MinInt8 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt8 - 1, math.MaxInt8} {
		for _, b := range []int8{math.MinInt8, math.MinInt8 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt8 - 1, math.MaxInt8} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedI8(method, a, b) })
				attempt(method, func() any { return sample.CalledI8(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceI8(a, b))
		}
		for _, method := range ofOne {
			attempt(method, func() any { return sample.CalculatedI8(method, a, 0) })
			attempt(method, func() any { return sample.CalledI8(method, a, 0) })
		}
		signs := sample.SignsI8(a)
		fmt.Printf("(%v, %v)\n", signs.Field0, signs.Field1)
		counts := sample.BitsI8(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsI8 := sample.LimitsI8()
	fmt.Printf("(%d, %d, %d)\n", limitsI8.Field0, limitsI8.Field1, limitsI8.Field2)
	for _, a := range []uint8{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint8 - 1, math.MaxUint8} {
		for _, b := range []uint8{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint8 - 1, math.MaxUint8} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedU8(method, a, b) })
				attempt(method, func() any { return sample.CalledU8(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceU8(a, b))
		}
		counts := sample.BitsU8(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsU8 := sample.LimitsU8()
	fmt.Printf("(%d, %d, %d)\n", limitsU8.Field0, limitsU8.Field1, limitsU8.Field2)
	for _, a := range []int16{math.MinInt16, math.MinInt16 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt16 - 1, math.MaxInt16} {
		for _, b := range []int16{math.MinInt16, math.MinInt16 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt16 - 1, math.MaxInt16} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedI16(method, a, b) })
				attempt(method, func() any { return sample.CalledI16(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceI16(a, b))
		}
		for _, method := range ofOne {
			attempt(method, func() any { return sample.CalculatedI16(method, a, 0) })
			attempt(method, func() any { return sample.CalledI16(method, a, 0) })
		}
		signs := sample.SignsI16(a)
		fmt.Printf("(%v, %v)\n", signs.Field0, signs.Field1)
		counts := sample.BitsI16(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsI16 := sample.LimitsI16()
	fmt.Printf("(%d, %d, %d)\n", limitsI16.Field0, limitsI16.Field1, limitsI16.Field2)
	for _, a := range []uint16{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint16 - 1, math.MaxUint16} {
		for _, b := range []uint16{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint16 - 1, math.MaxUint16} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedU16(method, a, b) })
				attempt(method, func() any { return sample.CalledU16(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceU16(a, b))
		}
		counts := sample.BitsU16(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsU16 := sample.LimitsU16()
	fmt.Printf("(%d, %d, %d)\n", limitsU16.Field0, limitsU16.Field1, limitsU16.Field2)
	for _, a := range []int32{math.MinInt32, math.MinInt32 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt32 - 1, math.MaxInt32} {
		for _, b := range []int32{math.MinInt32, math.MinInt32 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt32 - 1, math.MaxInt32} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedI32(method, a, b) })
				attempt(method, func() any { return sample.CalledI32(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceI32(a, b))
		}
		for _, method := range ofOne {
			attempt(method, func() any { return sample.CalculatedI32(method, a, 0) })
			attempt(method, func() any { return sample.CalledI32(method, a, 0) })
		}
		signs := sample.SignsI32(a)
		fmt.Printf("(%v, %v)\n", signs.Field0, signs.Field1)
		counts := sample.BitsI32(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsI32 := sample.LimitsI32()
	fmt.Printf("(%d, %d, %d)\n", limitsI32.Field0, limitsI32.Field1, limitsI32.Field2)
	for _, a := range []uint32{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint32 - 1, math.MaxUint32} {
		for _, b := range []uint32{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint32 - 1, math.MaxUint32} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedU32(method, a, b) })
				attempt(method, func() any { return sample.CalledU32(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceU32(a, b))
		}
		counts := sample.BitsU32(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsU32 := sample.LimitsU32()
	fmt.Printf("(%d, %d, %d)\n", limitsU32.Field0, limitsU32.Field1, limitsU32.Field2)
	for _, a := range []int64{math.MinInt64, math.MinInt64 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt64 - 1, math.MaxInt64} {
		for _, b := range []int64{math.MinInt64, math.MinInt64 + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt64 - 1, math.MaxInt64} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedI64(method, a, b) })
				attempt(method, func() any { return sample.CalledI64(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceI64(a, b))
		}
		for _, method := range ofOne {
			attempt(method, func() any { return sample.CalculatedI64(method, a, 0) })
			attempt(method, func() any { return sample.CalledI64(method, a, 0) })
		}
		signs := sample.SignsI64(a)
		fmt.Printf("(%v, %v)\n", signs.Field0, signs.Field1)
		counts := sample.BitsI64(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsI64 := sample.LimitsI64()
	fmt.Printf("(%d, %d, %d)\n", limitsI64.Field0, limitsI64.Field1, limitsI64.Field2)
	for _, a := range []uint64{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint64 - 1, math.MaxUint64} {
		for _, b := range []uint64{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint64 - 1, math.MaxUint64} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedU64(method, a, b) })
				attempt(method, func() any { return sample.CalledU64(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceU64(a, b))
		}
		counts := sample.BitsU64(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsU64 := sample.LimitsU64()
	fmt.Printf("(%d, %d, %d)\n", limitsU64.Field0, limitsU64.Field1, limitsU64.Field2)
	for _, a := range []int{math.MinInt, math.MinInt + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt - 1, math.MaxInt} {
		for _, b := range []int{math.MinInt, math.MinInt + 1, -3, -2, -1, 0, 1, 2, 3, 7, math.MaxInt - 1, math.MaxInt} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedIsize(method, a, b) })
				attempt(method, func() any { return sample.CalledIsize(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceIsize(a, b))
		}
		for _, method := range ofOne {
			attempt(method, func() any { return sample.CalculatedIsize(method, a, 0) })
			attempt(method, func() any { return sample.CalledIsize(method, a, 0) })
		}
		signs := sample.SignsIsize(a)
		fmt.Printf("(%v, %v)\n", signs.Field0, signs.Field1)
		counts := sample.BitsIsize(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsIsize := sample.LimitsIsize()
	fmt.Printf("(%d, %d, %d)\n", limitsIsize.Field0, limitsIsize.Field1, limitsIsize.Field2)
	for _, a := range []uint{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint - 1, math.MaxUint} {
		for _, b := range []uint{0, 1, 2, 3, 7, 8, 16, 200, math.MaxUint - 1, math.MaxUint} {
			for _, method := range methods {
				attempt(method, func() any { return sample.CalculatedUsize(method, a, b) })
				attempt(method, func() any { return sample.CalledUsize(method, a, b) })
			}
			fmt.Println(a, b, sample.DistanceUsize(a, b))
		}
		counts := sample.BitsUsize(a)
		fmt.Printf("(%d, %d, %d, %d)\n", counts.Field0, counts.Field1, counts.Field2, counts.Field3)
	}
	limitsUsize := sample.LimitsUsize()
	fmt.Printf("(%d, %d, %d)\n", limitsUsize.Field0, limitsUsize.Field1, limitsUsize.Field2)
	for _, a := range []int32{-7, 0, 1, 5} {
		meter := sample.Meter{Level: a, Scale: new(uint8(77))}
		attempt("receivers", func() any { return sample.Receivers(-a, meter) })
		attempt("in_order", func() any { return sample.InOrder(a) })
		attempt("skipped", func() any { return sample.Skipped(a) })
		attempt("passed", func() any { return sample.Passed(a) })
	}
	attempt("typed_later", func() any { return sample.TypedLater(40) })
	attempt("never_typed", func() any { return sample.NeverTyped() })
	attempt("literals", func() any { return sample.Literals() })
	attempt("constants", func() any { return sample.Constants([]uint8{9, 4, 6}, 3) })
	attempt("next_of_largest", func() any { return sample.NextOfLargest() })
	attempt("overflowing_constant", func() any { return sample.OverflowingConstant() })
	attempt("oversized_shift", func() any { return sample.OversizedShift(1) })
	attempt("divided_by_constant", func() any { return sample.DividedByConstant(1) })
	attempt("names", func() any { return sample.Names(200) })
	defer func() { fmt.Println(recover() != nil) }()
	sample.IndexOfLargest([]uint8{1})
}
