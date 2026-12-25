package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func main() {
	fmt.Println("before_its_line", sample.BeforeItsLine())
	fmt.Println("over_the_function", sample.OverTheFunction())
	fmt.Println("over_a_parameter", sample.OverAParameter(4))
	fmt.Println("under_a_local", sample.UnderALocal())
	fmt.Println("in_a_message", sample.InAMessage(8))
	fmt.Println("of_another_use", sample.OfAnotherUse())
	fmt.Println("of_its_own_name", sample.OfItsOwnName())
	fmt.Println("of_everything", sample.OfEverything(6))
	pair := sample.OverATypeParameter("text", strings.Clone)
	fmt.Println("over_a_type_parameter", pair.Field0, pair.Field1)
	fmt.Println("over_a_function_type", sample.OverAFunctionType(func(value uint8) uint8 { return value + 3 }))
	for _, count := range []uint8{3, 4} {
		fmt.Println("of_variants", sample.OfVariants(count))
	}
	fmt.Println("of_traits", sample.OfTraits(sample.Point{Field0: 5}))
	fmt.Println("of_a_module_inside", sample.OfAModuleInside())
	for count := range uint8(3) {
		fmt.Println("in_a_loop_or_a_closure", sample.InALoopOrAClosure(count))
	}
	fmt.Println("of_the_library", sample.OfTheLibrary("four"))
}
