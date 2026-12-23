package main

import (
	"fmt"

	"fixture/sample"
)

func shown(problem sample.AppError) string {
	switch problem := problem.(type) {
	case sample.AppErrorParse:
		if long, isLong := problem.Field0.(sample.ParseErrorLong); isLong {
			return fmt.Sprint("long ", long.Field0)
		}
		return "empty"
	case sample.AppErrorRange:
		if problem.Field0 == sample.RangeErrorLow {
			return "low"
		}
		return "high"
	case sample.AppErrorText:
		return "text " + problem.Field0
	case sample.AppErrorCode:
		return fmt.Sprint("code ", problem.Field0)
	case sample.AppErrorCodes:
		return fmt.Sprint("codes ", len(problem.Field0))
	}
	panic("another error")
}

func print(result sample.Result[uint, sample.AppError]) {
	if value, problem, ok := result.Get(); ok {
		fmt.Println(value)
	} else {
		fmt.Println(shown(problem))
	}
}

func main() {
	for _, text := range []string{"", "a", "ab", "abc", "abcd", "abcde", "abcdef"} {
		print(sample.Read(text))
		print(sample.Refused(text))
	}
	for _, problem := range sample.Codes(4) {
		fmt.Println(shown(problem))
	}
	for _, value := range []int32{-300, 0, 21} {
		fmt.Println(sample.Warmer(value), sample.Levels(value))
	}
}
