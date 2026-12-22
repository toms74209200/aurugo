package main

import (
	"fmt"

	"fixture/sample"
)

func plain[T any](value T) string {
	return fmt.Sprintf("%#v", value)
}

func number(value uint8) string {
	return fmt.Sprint(value)
}

func option[T any](inside func(T) string) func(sample.Option[T]) string {
	return func(option sample.Option[T]) string {
		if value, some := option.Get(); some {
			return "Some(" + inside(value) + ")"
		}
		return "None"
	}
}

func result[T, E any](inside func(T) string, failure func(E) string) func(sample.Result[T, E]) string {
	return func(result sample.Result[T, E]) string {
		value, err, ok := result.Get()
		if ok {
			return "Ok(" + inside(value) + ")"
		}
		return "Err(" + failure(err) + ")"
	}
}

func main() {
	fmt.Println("some", option(number)(sample.Present(0)))
	fmt.Println("none", option(number)(sample.Absent()))
	for _, a := range []uint8{0, 1, 2, 7} {
		fmt.Println("half", option(number)(sample.Half(a)))
		fmt.Println("with_paths", result(option(number), plain[bool])(sample.WithPaths(a)))
		fmt.Println("wrap", option(option(number))(sample.Wrap(sample.Half(a))))
		fmt.Println("literals", sample.Literals(a))
		fmt.Println("later", sample.Later(a))
		fmt.Println("later_error", result(number, plain[bool])(sample.LaterError(a)))
		fmt.Println("unknown", sample.Unknown(a))
	}
	for _, a := range []sample.Option[uint8]{sample.None[uint8](), sample.Some[uint8](0), sample.Some[uint8](9)} {
		fmt.Println("or", sample.Or(a, 5))
	}
	inner := []sample.Option[sample.Option[uint8]]{sample.None[sample.Option[uint8]](), sample.Some(sample.None[uint8]()), sample.Some(sample.Some[uint8](3))}
	fmt.Println("depth", sample.Depth(sample.None[sample.Option[sample.Option[uint8]]]()))
	for _, a := range inner {
		fmt.Println("depth", sample.Depth(sample.Some(a)))
	}
	for _, a := range []sample.Option[string]{sample.None[string](), sample.Some(""), sample.Some("one"), sample.Some("three")} {
		fmt.Println("text", sample.Text(a))
	}
	for _, a := range []sample.Option[string]{sample.None[string](), sample.Some(""), sample.Some("a")} {
		fmt.Println("is_empty", sample.IsEmpty(a))
	}
	for _, a := range []sample.Result[sample.Option[uint8], string]{
		sample.Ok[string](sample.None[uint8]()),
		sample.Ok[string](sample.Some[uint8](0)),
		sample.Ok[string](sample.Some[uint8](2)),
		sample.Ok[string](sample.Some[uint8](3)),
		sample.Err[sample.Option[uint8]](""),
		sample.Err[sample.Option[uint8]]("a"),
	} {
		fmt.Println("kind", sample.Kind(a))
	}
	fmt.Println("either", sample.Either(sample.Ok[uint8, uint8](0)), sample.Either(sample.Err[uint8, uint8](1)))

	options := []sample.Option[sample.Option[uint8]]{sample.None[sample.Option[uint8]](), sample.Some(sample.None[uint8]()), sample.Some(sample.Some[uint8](0)), sample.Some(sample.Some[uint8](1))}
	for _, a := range options {
		fmt.Println("is_some_of_none", sample.IsSomeOfNone(a))
		for _, b := range options {
			fmt.Println("equal", sample.Equal(a, b))
		}
	}

	first := sample.Node{Value: 1, Next: sample.NewBox(sample.None[sample.Node]())}
	second := sample.Chain(first)
	nodes := []sample.Node{first, second, sample.Chain(second), sample.Chain(first)}
	for _, a := range nodes {
		fmt.Println("last", sample.Last(a))
		for _, b := range nodes {
			fmt.Println("same_node", sample.SameNode(a, b))
		}
	}

	var people []sample.Person
	for a := range uint8(4) {
		people = append(people, sample.NewPerson("", a))
	}
	for _, a := range people {
		age := result(number, option(plain[string]))(a.Age)
		fmt.Println("new_person", plain(a.Name), option(plain[string])(a.Middle), age)
		for _, b := range people {
			fmt.Println("same_person", sample.SamePerson(a, b))
		}
	}
	var entries []sample.Entry
	for a := range uint8(6) {
		entries = append(entries, sample.NewEntry(a))
	}
	for _, a := range entries {
		fmt.Println("weight", sample.Weight(a))
		for _, b := range entries {
			fmt.Println("same_entry", sample.SameEntry(a, b))
		}
	}
	fmt.Println("borrowed", option(option(plain[string]))(sample.Borrowed("a")))

	type value = sample.Result[uint8, sample.Option[bool]]
	type failure = sample.Result[bool, uint8]
	for _, a := range []sample.Result[value, failure]{
		sample.Ok[failure](sample.Ok[sample.Option[bool], uint8](1)),
		sample.Ok[failure](sample.Err[uint8](sample.None[bool]())),
		sample.Ok[failure](sample.Err[uint8](sample.Some(false))),
		sample.Ok[failure](sample.Err[uint8](sample.Some(true))),
		sample.Err[value](sample.Ok[uint8](false)),
		sample.Err[value](sample.Ok[uint8](true)),
		sample.Err[value](sample.Err[bool, uint8](2)),
	} {
		fmt.Println("deepest", sample.Deepest(a))
	}
	for a := range uint8(4) {
		fmt.Println("number_of_color", sample.NumberOfColor(sample.NewColor(a)))
		shape := sample.NewShape(a)
		fmt.Println("size", sample.Size(shape))
		fmt.Println("is_square", sample.IsSquare(shape, 1), sample.IsSquare(shape, 2))
		fmt.Println("small", sample.Small(int(a)-1))
	}
}
