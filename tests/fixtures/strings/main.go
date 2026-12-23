package main

import (
	"fmt"

	"fixture/sample"
)

func show(what, text string) {
	fmt.Printf("%s = %x\n", what, text)
}

func attempt[T any](what string, calculate func() T) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println(what, "stops:", message)
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func main() {
	show("escapes", sample.Escapes())
	show("invisible", sample.Invisible())
	show("blank", sample.Blank())
	show("joined_and_varied", sample.JoinedAndVaried())
	show("marks_and_directions", sample.MarksAndDirections())
	show("outside_ascii", sample.OutsideAscii())
	show("raw", sample.Raw())
	show("raw_with_quotes", sample.RawWithQuotes())
	show("many_lines", sample.ManyLines())
	show("joined_lines", sample.JoinedLines())
	fmt.Println("comment_marks", sample.CommentMarks())
	fmt.Println("lengths_of_literals", sample.LengthsOfLiterals())
	for _, which := range []bool{false, true} {
		show("method_at_the_end", sample.MethodAtTheEnd(which))
	}

	texts := []string{"", "a", "ab", "b", "B", "é", "e\u0301", "値", "\uffff", "\U00010000", "a\x00"}
	for i, a := range texts {
		show("variables", sample.Variables(a))
		show("owned", sample.Owned(a))
		show("borrowed", sample.Borrowed(a))
		show("as_str", sample.AsStr(a))
		fmt.Println("passed", i, sample.Passed(a))
		fmt.Println("chains", i, sample.Chains(a))
		for _, which := range []bool{false, true} {
			fmt.Println("either_kind", i, which, sample.EitherKind(which, a))
			fmt.Println("method_of_branches", i, which, sample.MethodOfBranches(a, which))
		}
		for j, b := range texts {
			show("longer", sample.Longer(a, b))
			fmt.Println("same", i, j, sample.Same(a, b, b))
			fmt.Println("before", i, j, sample.Before(a, b))
			fmt.Println("owned_order", i, j, sample.OwnedOrder(a, b))
			fmt.Println("go_words", i, j, sample.GoWords(a, b))
		}
	}
	for _, a := range []string{"", "abc", "abcd"} {
		for _, b := range []uint8{1, 2, 200} {
			attempt(fmt.Sprintf("order_of_arguments %s %d", a, b), func() uint { return sample.OrderOfArguments(a, b) })
			attempt(fmt.Sprintf("order_of_comparison %s %d", a, b), func() bool { return sample.OrderOfComparison(a, b) })
		}
	}
}
