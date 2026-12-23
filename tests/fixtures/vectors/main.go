package main

import (
	"fmt"
	"math"
	"strings"

	"fixture/sample"
)

func attempt(what string, calculate func() string) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func plain[T any](calculate func() T) func() string {
	return func() string { return fmt.Sprint(calculate()) }
}

func shown[T any](values []T) string {
	texts := make([]string, len(values))
	for i, value := range values {
		texts[i] = fmt.Sprint(value)
	}
	return "[" + strings.Join(texts, ", ") + "]"
}

func list[T any](calculate func() []T) func() string {
	return func() string { return shown(calculate()) }
}

func shownRows(rows [][]uint8) string {
	texts := make([]string, len(rows))
	for i, row := range rows {
		texts[i] = shown(row)
	}
	return shown(texts)
}

func shownShelf(shelf sample.Shelf) string {
	return fmt.Sprintf("\"%s %s %s\"", shelf.Label, shown(shelf.Books), shownRows(shelf.Rows))
}

func orOther[T any](option sample.Option[T], other T) T {
	if value, some := option.Get(); some {
		return value
	}
	return other
}

func main() {
	attempt("empty", list(sample.Empty))
	attempt("without_elements", list(sample.WithoutElements))
	attempt("pushed_length", list(sample.PushedLength))
	for _, a := range []uint8{0, 1, 6, 127, 200, 255} {
		attempt("listed", list(func() []uint8 { return sample.Listed(a) }))
		attempt("in_parentheses", list(func() []uint8 { return sample.InParentheses(a) }))
		attempt("repeated_as_often_as_written", list(func() []uint8 { return sample.RepeatedAsOftenAsWritten(a) }))
		attempt("pushed", list(func() []uint8 { return sample.Pushed(a) }))
		attempt("popped", list(func() []uint8 {
			popped := sample.Popped(a)
			return []uint8{orOther(popped[0], 77), orOther(popped[1], 77)}
		}))
		attempt("cleared", list(func() []uint8 { return sample.Cleared(a) }))
		attempt("is_equal_when_cleared", plain(func() bool { return sample.IsEqualWhenCleared(a) }))
		attempt("sum_of_borrowed", plain(func() uint8 { return sample.SumOfBorrowed(a) }))
		attempt("stocked", func() string { return shownShelf(sample.Stocked(a)) })
		attempt("element_of_call", plain(func() uint8 { return sample.ElementOfCall(a) }))
		attempt("from_a_loop", list(func() []uint8 { return sample.FromALoop(a) }))
		attempt("named_like_go", list(func() []uint8 { return sample.NamedLikeGo(a) }))
		for _, b := range []uint{0, 1, 2, 3, math.MaxUint} {
			attempt("assigned", list(func() []uint8 { return sample.Assigned(b, a) }))
			attempt("calculated", list(func() []uint8 { return sample.Calculated(b, a) }))
			attempt("rows", func() string { return shownRows(sample.Rows(a, b)) })
		}
		for _, b := range []uint{0, 1, 5} {
			attempt("repeated", list(func() []uint8 { return sample.Repeated(a, b) }))
		}
	}
	lists := [][]uint8{nil, {0}, {3, 1, 2}, {9, 9, 1, 0, 200}, {100, 100, 50}, {5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5}}
	for _, values := range lists {
		copied := func() []uint8 { return append([]uint8{}, values...) }
		attempt("length", plain(func() uint { return sample.Length(values) }))
		attempt("length_of_slice", plain(func() uint { return sample.LengthOfSlice(values) }))
		attempt("is_empty", plain(func() bool { return sample.IsEmpty(values) }))
		attempt("last", plain(func() uint8 { return sample.Last(values) }))
		attempt("sum", plain(func() uint8 { return sample.Sum(values) }))
		attempt("sum_of_slice", plain(func() uint8 { return sample.SumOfSlice(values) }))
		attempt("turns", plain(func() uint8 { return sample.Turns(values) }))
		attempt("changed_elements", list(func() []uint8 { return sample.ChangedElements(copied()) }))
		attempt("assigned_elements", plain(func() uint8 { return sample.AssignedElements(copied()) }))
		attempt("by_index", list(func() []uint8 { return sample.ByIndex(values) }))
		attempt("sorted", list(func() []uint8 { return sample.Sorted(copied()) }))
		attempt("until_empty", plain(func() uint8 { return sample.UntilEmpty(copied()) }))
		attempt("drained", plain(func() uint8 { return sample.Drained(copied()) }))
		attempt("passed_as_slices", plain(func() uint8 { return sample.PassedAsSlices(copied()) }))
		attempt("at_the_largest_index", plain(func() uint8 { return sample.AtTheLargestIndex(values) }))
		for _, b := range []uint{0, 2, 4, 5, math.MaxUint} {
			attempt("at", plain(func() uint8 { return sample.At(values, b) }))
			attempt("found_at", plain(func() uint8 { return orOther(sample.FoundAt(values, b), 77) }))
		}
		for _, b := range []uint8{0, 5, 150} {
			attempt("first_above", plain(func() uint8 { return orOther(sample.FirstAbove(values, b), 77) }))
		}
	}
	for _, rows := range [][][]uint8{
		{},
		{{1, 2}, {0, 3}, {4, 6, 5}, {}},
		{{1, 9, 2}, {3}},
	} {
		attempt("with_labels", list(func() []uint8 { return sample.WithLabels(rows) }))
	}
	texts := []string{"ab", "é"}
	attempt("joined_sizes", plain(func() uint { return sample.JoinedSizes([]string{"ab", "é", ""}) }))
	attempt("first_of_strings", plain(func() bool { return orOther(sample.FirstOfStrings(texts), "") == "ab" }))
	attempt("first_of_strings", plain(func() bool {
		_, some := sample.FirstOfStrings(nil).Get()
		return some
	}))
	attempt("of_references", plain(func() uint { return sample.OfReferences(texts[1], "abc") }))
	for b := range uint(3) {
		attempt("relabeled", func() string {
			shelves := sample.Relabeled([]sample.Shelf{sample.Stocked(1), sample.Stocked(2)}, b)
			return strings.ReplaceAll(shownShelf(shelves[0])+shownShelf(shelves[1]), "\"\"", "")
		})
	}
}
