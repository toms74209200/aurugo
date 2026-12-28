package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	sample.OfEveryKey()
	sample.OfLargeMaps()
	sample.OfJumps()
	sample.OfNames()
	for start := range uint8(20) {
		m, other := sample.FragileValues(start), sample.FragileValues(start)
		first := sample.FirstFragile(m)
		clone := message(func() { sample.Copied(m) })
		fmt.Println("clone", clone == fmt.Sprint("clone of ", first))
		equality := message(func() { sample.Compared(m, other) })
		fmt.Println("equality", equality == fmt.Sprint("equality of ", first))
	}
}

func message(run func()) (stopped string) {
	defer func() {
		if message := recover(); message != nil {
			stopped = fmt.Sprint(message)
		}
	}()
	run()
	return "returned"
}
