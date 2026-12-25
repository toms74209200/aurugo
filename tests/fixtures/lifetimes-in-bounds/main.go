package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func itself(line sample.Line) sample.Line { return line }

func main() {
	line := sample.Line{Text: "a line"}
	kept := sample.Kept[sample.Line]{Of: line, Before: "before it"}
	fmt.Println(kept.Longer(), kept.Length())
	fmt.Println(strings.Join(kept.Beside(sample.Line{Text: "other"}), "|"))
	fmt.Println(sample.Kept[sample.Unit]{Of: sample.UnitSecond, Before: ""}.Longer())
	fmt.Println(sample.ChoiceText[sample.Line](sample.ChoiceOf[sample.Line]{Field0: line}))
	fmt.Println(sample.ChoiceText[sample.Line](sample.ChoicePlain[sample.Line]{Field0: "text"}))
	fmt.Println(sample.TextOf(line), sample.TextOf(sample.UnitFirst))
	fmt.Println(strings.Join(sample.Both(line, sample.Line{Text: "second"}, itself), "|"))
	fmt.Println(sample.JoinedLength(line, "with"))
	fmt.Println(sample.Length(line), sample.Length(sample.UnitFirst))
	fmt.Println(sample.AnyLength(line))
	fmt.Println(sample.Repeated(line, "with"), sample.RepeatedByAny(line))
	fmt.Println(sample.Changed(line, func(line sample.Line) string { return line.Text }))
	fmt.Println(strings.Join(sample.ByPath(kept, line), "|"))
	fmt.Println(sample.OfDyn(line, line))
}
