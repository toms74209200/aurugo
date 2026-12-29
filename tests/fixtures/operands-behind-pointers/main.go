package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	functions := []struct {
		name string
		call func(int32) string
	}{
		{"assigned", sample.Assigned},
		{"keys", sample.Keys},
		{"entries", sample.Entries},
		{"changed_by_calls", sample.ChangedByCalls},
		{"moved", sample.Moved},
		{"moved_by_functions", sample.MovedByFunctions},
		{"short_circuits", sample.ShortCircuits},
		{"elements", sample.Elements},
		{"parameters", sample.Parameters},
		{"lent", sample.Lent},
		{"lent_values", sample.LentValues},
		{"patterns", sample.Patterns},
		{"loops", sample.Loops},
		{"updates", sample.Updates},
		{"texts", sample.Texts},
		{"unchanged", sample.Unchanged},
	}
	for a := range int32(4) {
		for _, function := range functions {
			fmt.Println(function.name, function.call(a))
		}
	}
}
