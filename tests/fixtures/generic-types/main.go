package main

import (
	"fmt"
	"slices"
	"strings"

	"fixture/sample"
)

func show(tree sample.Tree[[]uint8]) string {
	node, isNode := tree.(sample.TreeNode[[]uint8])
	if !isNode {
		return "leaf"
	}
	children := []string{}
	for _, child := range node.Field1 {
		children = append(children, show(child))
	}
	return fmt.Sprintf("%d of (%s)", len(node.Field0), strings.Join(children, " "))
}

func stops(calculate func()) (stopped bool) {
	defer func() { stopped = recover() != nil }()
	calculate()
	return false
}

func itself[T any](value T) T { return value }

func option[T any](value sample.Option[T], show func(T) any) string {
	if inside, some := value.Get(); some {
		return fmt.Sprintf("Some(%v)", show(inside))
	}
	return "None"
}

func length(values []uint8) any { return len(values) }

func number[T any](value T) any { return value }

func main() {
	pair := sample.PairNew[uint8, uint8](200, 50)
	fmt.Println(sample.PairSum(pair))
	wide := sample.PairNew[uint8, uint8](200, 100)
	fmt.Println(stops(func() { sample.PairSum(wide) }))
	fmt.Println(pair.Swapped().WithFirst("a").Second)

	owned := sample.PairNew([]uint8{1, 2}, "x")
	doubled := owned.Doubled(slices.Clone[[]uint8])
	doubled.First[0] = 9
	fmt.Println(owned.First[0], doubled.First[0], doubled.Second[0])

	stack := sample.Lines()
	has := func(value uint8) bool { return stack.Has([]uint8{value}, slices.Equal[[]uint8]) }
	fmt.Println(has(3), has(4))
	twice := stack.PushedTwice([]uint8{7, 8}, slices.Clone[[]uint8])
	fmt.Println(stack.Len(), twice.Len())
	fmt.Println(sample.Longest(stack, sample.Lines()), sample.Longest(twice, sample.Lines()))
	fmt.Println(stack.Push([]uint8{9}), sample.Longest(stack, sample.Lines()))
	for range 4 {
		fmt.Println(option(stack.Pop(), length))
	}
	numbers := sample.StackNew[int8]()
	fmt.Println(option(sample.StackLargest(numbers), number))
	for _, number := range []int8{-3, 5, 4} {
		numbers.Push(number)
	}
	fmt.Println(option(sample.StackLargest(numbers), number))

	fmt.Println(sample.ByPair(1, "b"))
	fmt.Println(sample.ByPair(2, "b"))

	none := sample.None[sample.Link[[]uint8]]()
	last := sample.Link[[]uint8]{Value: []uint8{3}, Next: sample.NewBox(none)}
	first := sample.Link[[]uint8]{Value: []uint8{1, 2}, Next: sample.NewBox(sample.Some(last))}
	values := first.Values(slices.Clone[[]uint8])
	values[1][0] = 0
	fmt.Println(len(values), values[1][0], last.Value[0])

	fmt.Println(sample.InTwoFrames(3, 2).Area())
	fmt.Println(sample.InTwoFrames(0, 0).IsEmpty())
	frame := sample.Framed[sample.Square]{Inside: sample.Square{Side: 2}, Border: 1}
	fmt.Println(sample.Total(frame, frame))

	same := func(a, b string) bool { return a == b }
	for _, pair := range sample.Marked([]string{"a", "b", "a"}, "a", itself[string], same) {
		fmt.Println(pair.First, pair.Second)
	}
	bytes := [][]uint8{{1}, {}}
	for _, pair := range sample.Marked(bytes, []uint8{1}, slices.Clone[[]uint8], slices.Equal[[]uint8]) {
		fmt.Println(len(pair.First), pair.Second)
	}

	tree := sample.Grown([]uint8{4, 5})
	fmt.Println(show(tree), sample.TreeCount(tree))
	empty := sample.TreeValue[uint8](sample.TreeLeaf[uint8]{}, itself[uint8])
	fmt.Println(option(sample.TreeValue(tree, slices.Clone[[]uint8]), length), option(empty, number))
	fmt.Println(sample.SameTrees(tree, sample.Grown([]uint8{4, 5})))
	fmt.Println(sample.SameTrees(tree, sample.Grown([]uint8{4, 6})))

	nested := sample.Nested(6)
	nested.First.Second[0] = 1
	fmt.Println(nested.First.Second[0], nested.Second.First[0])
}
