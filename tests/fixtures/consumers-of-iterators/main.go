package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	values := []uint32{1, 2, 3, 4}
	names := []string{"a", "bcd", "ef"}
	sample.Ends(values, "aé b\nc d\n\ne")
	sample.Ends(nil, "")
	sample.Clones([]sample.Loud{sample.LoudNew(1), sample.LoudNew(2), sample.LoudNew(3)})
	sample.ByNumber(values)
	sample.Seeking(values, names)
	sample.Left(values)
	sample.Folds(values, names)
	sample.Folds(nil, nil)
	sample.Changes(values)
	sample.Changes(nil)
	sample.Numbers([]float64{0.1, 0.2, 0.3}, []float32{0.1, 0.2, 0.3, 16777216}, values)
	bag := sample.BagNew([]uint32{7, 8})
	fmt.Println(bag.Count(), bag.Position(8))
	bag.Show()
}
