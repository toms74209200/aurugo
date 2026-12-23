package main

import (
	"fmt"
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
		for _, which := range []bool{false, true} {
			show(fmt.Sprintf("set_later %s %t", a, which), sample.SetLater(a, which))
		}
		for _, b := range texts {
			show("joined "+a+" "+b, sample.JoinedWithEachKind(a, b, "c"))
			fmt.Println("conditions", a, b, sample.Conditions(a, b))
			fmt.Printf("in_loops %s %s %q\n", a, b, sample.InLoops([]string{a, b}, b))
		}
	}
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
