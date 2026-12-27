package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	cases := []struct {
		name string
		run  func()
	}{
		{"split_by_each_pattern", sample.SplitByEachPattern},
		{"split_by_literals_and_constants", sample.SplitByLiteralsAndConstants},
		{"lines_and_words", sample.LinesAndWords},
		{"every_character_as_whitespace", sample.EveryCharacterAsWhitespace},
		{"characters_and_bytes", sample.CharactersAndBytes},
		{"patterns_of_indices", sample.PatternsOfIndices},
		{"jumps", sample.Jumps},
		{"chains", sample.Chains},
		{"in_variables", sample.InVariables},
		{"replaced_while_used", sample.ReplacedWhileUsed},
		{"of_other_places", sample.OfOtherPlaces},
		{"calls_between_the_turns", sample.CallsBetweenTheTurns},
		{"counted", sample.Counted},
		{"in_order", sample.InOrder},
		{"panicking", sample.Panicking},
		{"panicking_before_the_loop", sample.PanickingBeforeTheLoop},
	}
	for _, called := range cases {
		fmt.Println(called.name)
		attempt(called.run)
	}
}

func attempt(run func()) {
	defer func() {
		if message := recover(); message != nil {
			fmt.Println("panics:", message)
		}
	}()
	run()
}
