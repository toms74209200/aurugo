package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	for _, text := range []string{sample.ManyLines(), sample.Raw(), sample.JoinedLines()} {
		fmt.Printf("%x\n", text)
	}
}
