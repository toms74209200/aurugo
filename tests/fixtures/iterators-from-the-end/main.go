package main

import "fixture/sample"

func main() {
	lists := [][]int32{{}, {1}, {2, 5}, {3, 4, 6}, {1, 2, 3, 4}, {3, 3}}
	texts := []string{"", "b", "abé \r\nc bb\n\n", "é éb x\ny ", " 世b界 é"}
	for index, values := range lists {
		for _, others := range lists {
			sample.Shown(values, others, texts[index%5])
			for order := range 64 {
				fronts := make([]bool, 6)
				for bit := range fronts {
					fronts[bit] = order>>bit&1 == 0
				}
				sample.BothEnds(values, others, fronts)
			}
		}
	}
}
