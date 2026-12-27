package main

import "fixture/sample"

func main() {
	lists := [][]int32{{}, {1}, {2, 5}, {3, 4, 6}, {1, 2, 3, 4}}
	for _, values := range lists {
		for _, others := range lists {
			for count := range uint(4) {
				sample.Shown(values, others, count)
			}
		}
	}
}
