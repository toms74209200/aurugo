package main

import (
	"fmt"
	"strings"

	"fixture/sample"
)

func main() {
	for b := range 256 {
		of := uint8(b)
		fmt.Println(b, sample.Class(of), sample.Chosen(of, true), sample.Chosen(of, false))
	}
	shown := []string{}
	for _, token := range sample.Tokens([]uint8("Let x_Y = 12*34;\t\xff 7")) {
		switch token := token.(type) {
		case sample.TokenNumber:
			shown = append(shown, fmt.Sprintf("Number(%d)", token.Field0))
		case sample.TokenWord:
			word := strings.ReplaceAll(fmt.Sprint(token.Field0), " ", ", ")
			shown = append(shown, fmt.Sprintf("Word(%s)", word))
		case sample.TokenOther:
			shown = append(shown, fmt.Sprintf("Other(%d)", token.Field0))
		}
	}
	fmt.Printf("[%s]\n", strings.Join(shown, ", "))
	sample.Values()
}
