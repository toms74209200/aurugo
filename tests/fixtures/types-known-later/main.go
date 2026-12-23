package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func show[T any](what string, calculate func() T) {
	defer func() {
		if recover() != nil {
			fmt.Println(what, "stops")
		}
	}()
	value := calculate()
	fmt.Println(what, "=", value)
}

func shown(result sample.Result[bool, int64]) string {
	value, err, ok := result.Get()
	if ok {
		return fmt.Sprint("ok ", value)
	}
	return fmt.Sprint("err ", err)
}

func main() {
	for _, a := range []bool{false, true} {
		show(fmt.Sprint("call ", a), func() bool { return sample.SetByACall(a) })
		show(fmt.Sprint("locals ", a), func() bool { return sample.SetThroughLocals(a) })
		show(fmt.Sprint("result ", a), func() int64 { return sample.SetByTheResult(a) })
		show(fmt.Sprint("error ", a), func() string { return shown(sample.PassedError(a)) })
		show(fmt.Sprint("error later ", a), func() string { return shown(sample.PassedErrorSetLater(a)) })
		show(fmt.Sprint("converted ", a), func() bool { return sample.ConvertedNumber(a) })
	}
	for _, a := range []uint8{0, 1, 2, 3, 4, 5, 6, 100, 127, 128, 254, 255} {
		show(fmt.Sprint("field ", a), func() uint8 { return sample.SetByAField(a) })
		show(fmt.Sprint("largest ", a), func() uint8 { return sample.LargestSum([]uint8{1, a, 7, a}) })
		show(fmt.Sprint("growth ", a), func() uint8 { return sample.Growth([]uint8{1, 3, a, a, 2}) })
		show(fmt.Sprint("halves ", a), func() uint8 { return sample.Halves(a) })
		show(fmt.Sprint("left ", a), func() bool { return sample.LeftToI32(a) })
		show(fmt.Sprint("parameter ", a), func() uint8 { return sample.TypeParameterOfBytes(a) })
		show(fmt.Sprint("borrowed ", a), func() uint8 { return sample.BorrowedValues(a) })
		show(fmt.Sprint("numbers ", a), func() bool { return sample.BorrowedNumbers(a) })
		show(fmt.Sprint("later ", a), func() bool { return sample.SetByALaterCalculation(a) })
		show(fmt.Sprint("through ", a), func() bool { return sample.SetThroughLaterCalculations(a) })
		show(fmt.Sprint("default ", a), func() uint8 { return sample.SetAfterTheDefault(a) })
	}
	for _, words := range []string{"", "a", "a a", "b b a b", "c b a a"} {
		show("words "+words, func() uint { return sample.RepeatedWords(strings.Split(words, " ")) })
	}
	for _, sought := range [][]uint8{{}, {1}, {1, 2}} {
		lists := [][]uint8{{1}, {1}, {1, 2}, {}, {1}}
		show(fmt.Sprint("lists ", len(sought)), func() uint { return sample.RepeatedLists(lists, sought) })
	}
}
