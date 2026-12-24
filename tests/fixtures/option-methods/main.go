package main

import (
	"fmt"
	"slices"
	"strings"

	"fixture/sample"
)

func main() {
	for _, a := range []sample.Option[uint8]{sample.None[uint8](), sample.Some[uint8](0), sample.Some[uint8](3)} {
		for _, r := range []sample.Result[uint8, string]{sample.Ok[string, uint8](1), sample.Err[uint8]("e")} {
			fmt.Println("holds", sample.Holds(a, r))
		}
	}
	for _, value := range []uint8{1, 5, 6, 11} {
		fmt.Println("in_order", list(sample.InOrder(value).Values))
	}
	fmt.Println("chained", result(sample.Chained(sample.None[uint8](), 1)))
	fmt.Println("chained", result(sample.Chained(sample.Some[uint8](2), 1)))
	fmt.Println("chained", result(sample.Chained(sample.Some[uint8](2), 5)))
	for _, a := range []sample.Option[sample.Shape]{sample.None[sample.Shape](), sample.Some[sample.Shape](sample.ShapeEmpty{})} {
		fmt.Println("shapes", shape(sample.Shapes(a)))
	}
	point := sample.Point{X: 5, Y: 6}
	for _, a := range []sample.Option[sample.Point]{sample.None[sample.Point](), sample.Some(point)} {
		for _, made := range []sample.Result[sample.Point, sample.Shape]{sample.Failed(a), sample.Unknown(a)} {
			if point, err, ok := made.Get(); ok {
				fmt.Println("made", point.X, point.Y)
			} else {
				fmt.Println("not made", shape(err))
			}
		}
		for _, r := range []sample.Result[sample.Point, uint8]{sample.Ok[uint8](point), sample.Err[sample.Point](uint8(1))} {
			point := sample.Points(a, r)
			fmt.Println("points", point.X, point.Y)
		}
	}
	for _, r := range []sample.Result[uint8, string]{sample.Ok[string, uint8](1), sample.Err[uint8]("e")} {
		parts := sample.Parts(r)
		fmt.Println("parts", option(parts.Field0), option(parts.Field1))
	}
	none := sample.Numbers(sample.None[float32](), sample.None[rune](), sample.None[int64]())
	some := sample.Numbers(sample.Some[float32](0.5), sample.Some('x'), sample.Some[int64](-1))
	for _, numbers := range []sample.Tuple3[float32, rune, sample.Result[int64, float32]]{none, some} {
		fmt.Println("numbers", numbers.Field0, string(numbers.Field1), result(numbers.Field2))
	}
	shapes := []sample.Option[sample.Shape]{
		sample.None[sample.Shape](),
		sample.Some[sample.Shape](sample.ShapeDot{Field0: point}),
		sample.Some[sample.Shape](sample.ShapeNamed{Name: "n", Sides: 4}),
		sample.Some[sample.Shape](sample.ShapeEmpty{}),
	}
	for _, shape := range shapes {
		for _, names := range []sample.Option[[]string]{sample.None[[]string](), sample.Some([]string{"a", "b"})} {
			for _, read := range []sample.Result[[]uint8, string]{sample.Ok[string]([]uint8{1, 2, 3}), sample.Err[[]uint8]("bad")} {
				held := sample.Held{Shape: shape, Names: names, Read: read}
				fmt.Println("sides", sample.Sides(held))
				fmt.Println("borrowed", sample.Borrowed(held, []string{"none"}))
				copies := held.Copies()
				all := "none"
				if names, isSome := copies.Field0.Get(); isSome {
					all = strings.Join(names, ",")
				}
				fmt.Println("copies", all, copies.Field1)
			}
		}
	}
	for _, a := range []sample.Option[string]{sample.None[string](), sample.Some(""), sample.Some("é")} {
		fmt.Println("text", sample.Text(a, "b"), sample.Text(a, ""))
	}
	for _, items := range [][]uint8{{}, {1}, {1, 2}} {
		found := sample.Found(items, slices.Repeat([]sample.Point{point}, len(items)))
		y := sample.None[uint8]()
		if point, isSome := found.Field1.Get(); isSome {
			y = sample.Some(point.Y)
		}
		fmt.Println("found", option(found.Field0), option(y), found.Field2)
	}
	clone := slices.Clone[[]uint8]
	fmt.Println("or_other", list(sample.OrOther(sample.None[[]uint8](), []uint8{1}, clone)))
	fmt.Println("or_other", list(sample.OrOther(sample.Some([]uint8{2}), []uint8{1}, clone)))
	inside := sample.None[uint8]()
	fmt.Println("nested", sample.Nested(sample.None[sample.Option[uint8]]()))
	fmt.Println("nested", sample.Nested(sample.Some(inside)))
	fmt.Println("nested", sample.Nested(sample.Some(sample.Some[uint8](3))))
	fmt.Println("unit", sample.Unit(sample.None[struct{}]()), sample.Unit(sample.Some(struct{}{})))
	own := sample.Own(8)
	fmt.Println("own", own.Field0, own.Field1, own.Field2, own.Field3, own.Field4, sample.SlotNew(1).Ok())
}

func option[T any](value sample.Option[T]) string {
	if inside, isSome := value.Get(); isSome {
		return fmt.Sprint("some ", fmt.Sprint(inside))
	}
	return "none"
}

func result[T, E any](value sample.Result[T, E]) string {
	inside, err, isOk := value.Get()
	if isOk {
		return "ok " + fmt.Sprint(inside)
	}
	return "err " + fmt.Sprint(err)
}

func shape(shape sample.Shape) string {
	switch shape := shape.(type) {
	case sample.ShapeDot:
		return fmt.Sprintf("dot %d %d", shape.Field0.X, shape.Field0.Y)
	case sample.ShapeNamed:
		return fmt.Sprintf("named %s %d", shape.Name, shape.Sides)
	default:
		return "empty"
	}
}

func list(values []uint8) string {
	texts := make([]string, len(values))
	for i, value := range values {
		texts[i] = fmt.Sprint(value)
	}
	return "[" + strings.Join(texts, ", ") + "]"
}
