package main

import (
	"fmt"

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

func option(option sample.Option[uint8]) string {
	if value, some := option.Get(); some {
		return fmt.Sprintf("Some(%d)", value)
	}
	return "None"
}

func label(calculate func() sample.Label) func() string {
	return func() string {
		label := calculate()
		return fmt.Sprintf("(%d, %d)", label.First, label.Second)
	}
}

func node(calculate func() sample.Node) func() string {
	return func() string {
		node := calculate()
		link := node.Link.Get()
		number := sample.None[uint8]()
		if next, some := link.Next.Get(); some {
			number = sample.Some(next.Number)
		}
		return fmt.Sprintf("(%d, %d, %d, %s)", node.Number, link.Label.First, link.Label.Second, option(number))
	}
}

func outer(calculate func() sample.Outer) func() string {
	return func() string {
		outer := calculate()
		side := sample.None[uint8]()
		if square, isSquare := outer.Inner.Shape.(sample.ShapeSquare); isSquare {
			side = sample.Some(square.Field0)
		}
		return fmt.Sprintf("(%d, %s, %s)", outer.Inner.Count, option(side), option(outer.Limit))
	}
}

func main() {
	next := sample.Node{
		Link:   sample.NewBox(sample.Link{Next: sample.None[sample.Node](), Label: sample.Label{First: 3, Second: 4}}),
		Number: 9,
	}
	bytes := []uint8{0, 1, 2, 3, 4, 5, 6, 77, 78, 127, 128, 254, 255}
	for _, a := range bytes {
		attempt("one_after_the_other", plain(func() uint8 { return sample.OneAfterTheOther(a) }))
		attempt("typed_later", plain(func() uint64 { return sample.TypedLater(uint64(a)) }))
		attempt("assigned_later", plain(func() uint8 { return sample.AssignedLater(a) }))
		attempt("never_read", plain(func() uint8 { return sample.NeverRead(a) }))
		attempt("read_before_the_change", plain(func() uint8 { return sample.ReadBeforeTheChange(a) }))
		attempt("compared_before_the_change", plain(func() bool { return sample.ComparedBeforeTheChange(a) }))
		attempt("value_of_option_before_the_change", func() string {
			return option(sample.ValueOfOptionBeforeTheChange(sample.Some(a)))
		})
		attempt("in_an_arm", plain(func() uint8 { return sample.InAnArm(sample.Some(a)) }))
		attempt("left_to_the_caller", plain(func() bool {
			return sample.LeftToTheCaller(sample.Inner{Count: a, Shape: sample.ShapeDot{}})
		}))
		for _, shape := range []sample.Shape{sample.ShapeDot{}, sample.ShapeSquare{Field0: a}, sample.ShapeSquare{Field0: 77}} {
			for _, b := range bytes {
				inner := sample.Inner{Count: a, Shape: shape}
				attempt("from_branches", plain(func() uint8 { return sample.FromBranches(b, shape) }))
				attempt("of_a_parameter", plain(func() uint8 { return sample.OfAParameter(b, inner).Count }))
				attempt("in_nested_fields", outer(func() sample.Outer {
					return sample.InNestedFields(sample.Outer{Inner: inner, Limit: sample.Some[uint8](76)}, b)
				}))
			}
		}
		for _, b := range bytes {
			both := sample.Label{First: a, Second: b}
			attempt("fields_before_the_change", label(func() sample.Label { return sample.FieldsBeforeTheChange(both) }))
			attempt("after_a_borrow", label(func() sample.Label { return sample.AfterABorrow(both) }))
			first := sample.Node{Link: sample.NewBox(sample.Link{Next: sample.None[sample.Node](), Label: both}), Number: a}
			attempt("in_boxes", node(func() sample.Node { return sample.InBoxes(first, sample.Some(next)) }))
			attempt("in_boxes", node(func() sample.Node { return sample.InBoxes(first, sample.None[sample.Node]()) }))
			attempt("whole_box", plain(func() bool { return sample.WholeBox(first, next) }))
			attempt("whole_box", plain(func() bool { return sample.WholeBox(next, first) }))
		}
		for _, b := range []bool{false, true} {
			attempt("conditions", plain(func() bool { return sample.Conditions(b, a) }))
		}
	}
	attempt("in_an_arm", plain(func() uint8 { return sample.InAnArm(sample.None[uint8]()) }))
	attempt("value_of_option_before_the_change", func() string {
		return option(sample.ValueOfOptionBeforeTheChange(sample.None[uint8]()))
	})
	for _, b := range []bool{false, true} {
		fmt.Println("strings =", sample.Strings("a", b))
	}
}
