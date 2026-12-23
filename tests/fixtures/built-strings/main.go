package main

import (
	"fmt"
	"math"
	"strings"

	"fixture/sample"
)

func main() {
	texts := []string{"", "a", "ab", "é値"}
	for _, a := range texts {
		show("from_each_kind "+a, sample.FromEachKind(a, a, a))
		show("order_of_changes "+a, sample.OrderOfChanges(a))
		show("changed_alone "+a, sample.ChangedAlone(a))
		fmt.Printf("read_while_changed %s %q\n", a, sample.ReadWhileChanged(a))
		fmt.Printf("names_of_go %s %q\n", a, sample.NamesOfGo(a))
		fmt.Println("own_type", a, sample.OwnType(a))
		for _, which := range []bool{false, true} {
			show(fmt.Sprintf("set_later %s %t", a, which), sample.SetLater(a, which))
		}
		for _, b := range texts {
			show("joined "+a+" "+b, sample.JoinedWithEachKind(a, b, "c"))
			fmt.Println("conditions", a, b, sample.Conditions(a, b))
			fmt.Printf("in_loops %s %s %q\n", a, b, sample.InLoops([]string{a, b}, b))
		}
	}
	fmt.Println("of_signed smallest", sample.OfSigned(math.MinInt8, math.MinInt16, math.MinInt32, math.MinInt64, math.MinInt))
	fmt.Println("of_signed largest", sample.OfSigned(math.MaxInt8, math.MaxInt16, math.MaxInt32, math.MaxInt64, math.MaxInt))
	fmt.Println("of_signed between", sample.OfSigned(-1, 0, 1, -10, 100))
	fmt.Println("of_unsigned largest", sample.OfUnsigned(math.MaxUint8, math.MaxUint16, math.MaxUint32, math.MaxUint64, math.MaxUint))
	fmt.Println("of_unsigned smallest", sample.OfUnsigned(0, 0, 0, 0, 0))
	fmt.Println("of_references", sample.OfReferences(math.MinInt64, true, []uint8{0, 255}))
	fmt.Println("of_references empty", sample.OfReferences(0, false, nil))
	show("of_literals", sample.OfLiterals())
	show("of_calculations", sample.OfCalculations(-7, 7))
	show("of_calculations even", sample.OfCalculations(8, -9))
	fmt.Println("numbered", sample.Numbered("", 5))
	fmt.Println("numbered longer", sample.Numbered("x", 12))
	for form := range uint8(3) {
		for _, places := range [][2]uint{{0, 2}, {0, 1}, {0, 9}, {1, 2}, {1, 9}} {
			result := attempt(func() string { return sample.OrderOfStops(form, places[0], places[1]) })
			fmt.Println("order_of_stops", form, places[0], places[1], result)
		}
	}
}

func show(what string, texts []string) {
	quoted := make([]string, len(texts))
	for i, text := range texts {
		quoted[i] = fmt.Sprintf("%q", text)
	}
	fmt.Printf("%s [%s]\n", what, strings.Join(quoted, ", "))
}

func attempt(calculate func() string) (result string) {
	defer func() {
		switch message := recover().(type) {
		case nil:
		case error:
			result = "index out of range"
		default:
			result = fmt.Sprint(message)
		}
	}()
	return calculate()
}
