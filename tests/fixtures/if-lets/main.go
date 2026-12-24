package main

import "fixture/sample"

func main() {
	one := sample.MakeNode(1, sample.None[sample.Node]())
	two := sample.MakeNode(2, sample.Some(one))
	sample.OfOptions()
	sample.OfNumbers()
	sample.OfResults()
	sample.OfShapes()
	sample.OfNodes(one, two)
}
