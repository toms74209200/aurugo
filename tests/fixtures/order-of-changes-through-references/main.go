package main

import "fixture/sample"

func main() {
	sample.Arguments()
	sample.Options()
	sample.Assignments()
	sample.Results()
	sample.Borrows()
	sample.Conditions()
	sample.Receivers("abcdefghij", []int32{1, 2, 3}, []int32{4, 5, 6})
}
