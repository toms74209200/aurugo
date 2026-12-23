package main

import (
	"cmp"
	"fmt"
	"maps"
	"math"
	"slices"
	"strings"

	"fixture/sample"
)

func attempt(what string, calculate func() string) {
	defer func() {
		if reason := recover(); reason != nil {
			if text, isText := reason.(string); isText {
				fmt.Println(what, "stops with", text)
			} else {
				fmt.Println(what, "stops")
			}
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func one(value any) string {
	switch value := value.(type) {
	case string:
		return fmt.Sprintf("%q", value)
	case []uint32:
		return shown(value)
	case []uint8:
		return shown(value)
	default:
		return fmt.Sprint(value)
	}
}

func shown[T any](values []T) string {
	texts := make([]string, len(values))
	for i, value := range values {
		texts[i] = one(value)
	}
	return "[" + strings.Join(texts, ", ") + "]"
}

func sorted[K cmp.Ordered, V any](entries map[K]V) string {
	keys := slices.Sorted(maps.Keys(entries))
	texts := make([]string, len(keys))
	for i, key := range keys {
		texts[i] = fmt.Sprintf("(%s, %s)", one(key), one(entries[key]))
	}
	return "[" + strings.Join(texts, ", ") + "]"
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

func main() {
	attempt("empty", func() string { return sorted(sample.Empty()) })
	attempt("by_its_path", func() string { return sorted(sample.ByItsPath()) })
	for _, a := range []uint8{0, 1, 2, 3, 6, 255} {
		attempt("inserted", func() string { return sorted(sample.Inserted(a)) })
		attempt("replaced", func() string { return one(orOther(sample.Replaced(a))) })
		attempt("values_of_changes", func() string { return shown(flat(sample.ValuesOfChanges(a))) })
		attempt("sizes", func() string { return shown(sample.Sizes(a)) })
		attempt("sizes_between_changes", func() string { return shown(sample.SizesBetweenChanges(a)) })
		attempt("nested", func() string {
			nested := sample.Nested(a)
			return fmt.Sprintf("(%s, %s, %d)", sorted(nested[1]), sorted(nested[2]), len(nested))
		})
		for b := range uint(3) {
			attempt("in_a_vec", func() string {
				inside := sample.InAVec(b, a)
				return fmt.Sprintf("(%s, %s)", sorted(inside[0]), sorted(inside[1]))
			})
		}
		for _, b := range []uint8{0, 1, 6} {
			attempt("first_of_many", func() string {
				return one(sample.FirstOfMany(map[uint8][]uint8{0: {}, 1: {b, 2}}, a))
			})
		}
	}
	for _, entries := range []map[uint8]uint8{{}, {1: 2}, {0: 0, 3: 9, 100: 200, 7: 1}} {
		attempt("sums", func() string { return shown(sample.Sums(entries)) })
		attempt("halved", func() string { return sorted(sample.Halved(maps.Clone(entries))) })
		for _, limit := range []uint8{0, 9, 200} {
			attempt("above", func() string { return one(sample.Above(entries, limit)) })
		}
	}
	texts := map[string]uint8{"a": 1, "é": 2}
	for _, a := range []string{"", "a", "b", "é"} {
		attempt("removed", func() string { return sorted(sample.Removed(a)) })
		attempt("found", func() string { return one(sample.Found(texts, a)) })
		attempt("found_by_string", func() string { return one(sample.FoundByString(texts, a)) })
		attempt("entry", func() string { return one(sample.Entry(texts, a)) })
	}
	numbers := map[int32]int32{-1: 5, 0: 7, 1: math.MaxInt32, 2: 1}
	for _, a := range []int32{0, 1, 2, 3, math.MinInt32} {
		attempt("by_number", func() string { return one(sample.ByNumber(numbers, a)) })
	}
	for _, words := range [][]string{{}, {"a"}, {"b", "a", "b", "", "b"}} {
		attempt("count", func() string { return sorted(sample.Count(words)) })
		attempt("count_of_borrowed", func() string { return sorted(sample.CountOfBorrowed(words)) })
		attempt("indexed", func() string {
			index := sample.Indexed([][]string{words, {"a"}, words})
			return fmt.Sprintf("(%q, %s)", index.Name, sorted(index.Lines))
		})
	}
	for _, kind := range []sample.Kind{
		sample.KindPlain{},
		sample.KindNamed{Field0: "a"},
		sample.KindNamed{Field0: ""},
		sample.KindAt{X: 1, Y: -1},
		sample.KindAt{X: 1, Y: 1},
	} {
		attempt("of_kinds", func() string { return shown(sample.OfKinds(kind)) })
	}
	for _, color := range []sample.Color{sample.ColorRed, sample.ColorGreen} {
		attempt("of_colors", func() string { return one(orOther(sample.OfColors(color))) })
		attempt("to_kinds", func() string {
			kinds := sample.ToKinds(color)
			plain := sample.Kind(sample.KindPlain{})
			return fmt.Sprintf("(%d, %t, %t)", len(kinds), kinds[color] == plain, kinds[sample.ColorGreen] == plain)
		})
	}
	outside := sample.NewBox(sample.None[sample.Place]())
	inner := sample.Place{Name: "a", Inside: outside}
	places := []sample.Place{
		{Name: "a", Inside: outside},
		{Name: "a", Floor: sample.Some[uint8](0), Inside: outside},
		{Name: "a", Inside: sample.NewBox(sample.Some(inner))},
		{Name: "a", Inside: sample.NewBox(sample.Some(inner))},
	}
	for _, a := range places {
		for _, b := range places {
			attempt("of_places", func() string { return one(sample.OfPlaces(a, b)) })
		}
	}
	type result = sample.Result[uint8, bool]
	for _, a := range []sample.Option[result]{
		sample.None[result](),
		sample.Some(sample.Ok[bool](uint8(1))),
		sample.Some(sample.Ok[bool](uint8(0))),
		sample.Some(sample.Err[uint8](true)),
		sample.Some(sample.Err[uint8](false)),
	} {
		attempt("of_options", func() string { return one(sample.OfOptions(a)) })
	}
}
