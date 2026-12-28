package main

import "fixture/sample"

func main() {
	sample.Arguments()
	sample.Options()
	sample.Assignments()
	sample.GenericAssignments()
	sample.AssignmentsOfTypesKnownLater()
	sample.Results()
	sample.Borrows()
	sample.Conditions()
	sample.BoxedReceivers([]int32{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11}, []int32{40, 50, 60})
	sample.Receivers("abcdefghij", []int32{1, 2, 3}, []int32{4, 5, 6})
}
