package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	fmt.Println(sample.SquaredSum(uint8(2), 3), sample.SquaredSum(int32(-4), 1))
	fmt.Println(sample.Both())
	for _, farm := range sample.Farms() {
		fmt.Println("numbers", sample.Numbers(farm))
		for _, volume := range sample.Volumes(farm) {
			fmt.Println("volume", volume)
		}
	}
}
