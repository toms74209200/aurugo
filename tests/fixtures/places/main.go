package main

import (
	"fmt"
	"regexp"
	"strings"

	"fixture/sample"
)

var outOfRange = regexp.MustCompile(`^runtime error: index out of range \[(\d+)\] with length (\d+)$`)

func attempt(what string, calculate func() string) {
	defer func() {
		if reason := recover(); reason != nil {
			text := fmt.Sprint(reason)
			if index := outOfRange.FindStringSubmatch(text); index != nil {
				fmt.Println(what, "stops at", index[1], "of", index[2])
			} else {
				fmt.Println(what, "stops with", text)
			}
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func shown[T any](values []T) string {
	texts := make([]string, len(values))
	for i, value := range values {
		texts[i] = fmt.Sprint(value)
	}
	return "[" + strings.Join(texts, ", ") + "]"
}

func shownRows(rows [][]uint8) string {
	texts := make([]string, len(rows))
	for i, row := range rows {
		texts[i] = shown(row)
	}
	return shown(texts)
}

func shownTail(tail sample.Tail) string {
	text := "None"
	if head, some := tail.Head.Get(); some {
		text = shownHead(head)
	}
	return fmt.Sprintf("%s %d %s", shown(tail.Items), tail.Count, text)
}

func shownHead(head sample.Head) string {
	texts := make([]string, len(head.Tails))
	for i, tail := range head.Tails {
		texts[i] = shownTail(tail)
	}
	return fmt.Sprintf("(%s | %s)", shownTail(head.Tail.Get()), strings.Join(texts, " | "))
}

func orOther(option sample.Option[uint8]) uint8 {
	if value, some := option.Get(); some {
		return value
	}
	return 77
}

func flat(options []sample.Option[uint8]) []uint8 {
	values := make([]uint8, len(options))
	for i, option := range options {
		values[i] = orOther(option)
	}
	return values
}

func runs(calculate func()) (done bool) {
	defer func() { done = recover() == nil }()
	calculate()
	return
}

func main() {
	head := sample.Head{Tail: sample.NewBox(sample.Tail{Count: 1})}
	for _, list := range [][]uint8{{}, {1}, {3, 4}, {10, 200, 30, 40}, {1, 2, 3, 4, 5, 6}} {
		l := func() []uint8 { return append([]uint8{}, list...) }
		attempt("index_from_the_value", func() string { return shown(sample.IndexFromTheValue(l())) })
		attempt("popped_between_operands", func() string { return shown(flat(sample.PoppedBetweenOperands(l()))) })
		attempt("lengths_between_changes", func() string { return shown(sample.LengthsBetweenChanges(l())) })
		attempt("read_through_a_reference", func() string { return shown(sample.ReadThroughAReference(l())) })
		attempt("returned_length_of_moved", func() string { return shown(sample.ReturnedLengthOfMoved(l())) })
		for _, b := range []uint{0, 1, 3, 5} {
			attempt("value_with_branches", func() string { return shown(sample.ValueWithBranches(l(), b)) })
			attempt("elements_beside_statements", func() string { return fmt.Sprint(sample.ElementsBesideStatements(l(), b)) })
			for _, c := range []uint8{0, 20, 200} {
				attempt("value_before_index", func() string { return shown(sample.ValueBeforeIndex(l(), b, c)) })
				attempt("value_before_check", func() string { return shown(sample.ValueBeforeCheck(l(), b, c)) })
				attempt("value_kept", func() string { return shown(sample.ValueKept(l(), c)) })
				attempt("calculated", func() string { return shown(sample.Calculated(l(), b, c)) })
				attempt("calculated_with_statements", func() string { return shown(sample.CalculatedWithStatements(l(), c)) })
				attempt("elements_before_calls", func() string { return fmt.Sprint(sample.ElementsBeforeCalls(l(), b, c)) })
			}
			for _, c := range []uint{0, 2, 4} {
				attempt("element_as_value", func() string { return shown(sample.ElementAsValue(l(), b, c)) })
				attempt("calculated_with_a_reference", func() string {
					return shown(sample.CalculatedWithAReference(l(), []uint8{1, 2}, b, c))
				})
			}
		}
		for _, count := range []uint8{0, 1, 254} {
			tail := func() sample.Tail { return sample.Tail{Items: l(), Count: count, Head: sample.Some(head)} }
			attempt("changed_beside_an_argument", func() string {
				return `"` + shownTail(sample.ChangedBesideAnArgument(tail())) + `"`
			})
			attempt("in_boxes", func() string {
				before := sample.Head{Tail: sample.NewBox(tail()), Tails: []sample.Tail{tail()}}
				text := shownHead(before)
				changed := shownHead(sample.InBoxes(sample.Copied(before)))
				return fmt.Sprintf("(%t, %q)", text == shownHead(before), changed)
			})
			for _, c := range []uint8{1, 200} {
				attempt("elements_in_structs", func() string {
					tails := []sample.Tail{{Count: count}, tail()}
					found := make([]bool, 3)
					for b := range found {
						found[b] = runs(func() { sample.ElementsInStructs(tails, uint(b), c) })
					}
					return fmt.Sprintf("(%s, %q)", shown(found), shownTail(sample.ElementsInStructs(tails, 1, c)))
				})
			}
		}
	}
	for _, grid := range [][][]uint8{{}, {{1, 2}, {255}}, {{}, {7, 8, 9}, {200, 200, 200, 200, 200}}} {
		copied := func() [][]uint8 {
			rows := make([][]uint8, len(grid))
			for i, row := range grid {
				rows[i] = append([]uint8{}, row...)
			}
			return rows
		}
		for _, b := range []uint{0, 1, 2, 5} {
			attempt("rows_with_statements", func() string { return shownRows(sample.RowsWithStatements(copied(), b)) })
			attempt("cleared_rows", func() string { return shownRows(sample.ClearedRows(copied(), b)) })
			attempt("popped_from_rows", func() string { return fmt.Sprint(orOther(sample.PoppedFromRows(copied(), b))) })
			for _, c := range []uint{0, 1, 5} {
				attempt("rows", func() string { return shownRows(sample.Rows(copied(), b, c)) })
			}
		}
	}
}
