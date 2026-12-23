package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
	"unicode"

	"golang.org/x/text/unicode/norm"
)

const columns = 64

func quoted(text []rune) string {
	lines := []string{}
	for line := range slices.Chunk(text, columns) {
		lines = append(lines, string(line))
	}
	return "\"" + strings.Join(lines, "\\\n    ") + "\""
}

func main() {
	first, last := []rune{}, []rune{}
	respelled, normal := []rune{}, []rune{}
	before, after := map[rune][]rune{}, map[rune][]rune{}
	for r := range rune(unicode.MaxRune + 1) {
		if r != '_' && !unicode.IsLetter(r) && !unicode.IsDigit(r) {
			continue
		}
		composed := []rune(norm.NFC.String(string(r)))
		if len(composed) > 1 {
			continue
		}
		if composed[0] != r {
			respelled, normal = append(respelled, r), append(normal, composed[0])
			continue
		}
		parts := []rune(norm.NFD.String(string(r)))
		continuesOthers := !norm.NFC.PropertiesString(string(r)).BoundaryBefore()
		switch {
		case continuesOthers && len(parts) > 1:
		case len(last) > 0 && last[len(last)-1] == r-1:
			last[len(last)-1] = r
		default:
			first, last = append(first, r), append(last, r)
		}
		if unicode.Is(unicode.Hangul, r) {
			continue
		}
		for at, mark := range parts[1:] {
			others := slices.Delete(slices.Clone(parts), at+1, at+2)
			letter := []rune(norm.NFC.String(string(others)))
			apart := string(letter[0]) + string(mark)
			isPair := len(letter) == 1 && norm.NFD.String(apart) == string(parts)
			if isPair && !slices.Contains(after[mark], r) {
				before[mark] = append(before[mark], letter[0])
				after[mark] = append(after[mark], r)
			}
		}
	}

	fmt.Printf("pub(super) const LETTERS: [&str; 2] = [%s, %s];\n\n", quoted(first), quoted(last))
	fmt.Printf("pub(super) const RESPELLED: [&str; 2] = [%s, %s];\n\n", quoted(respelled), quoted(normal))
	fmt.Printf("pub(super) const COMPOSED: [(char, [&str; 2]); %d] = [\n", len(before))
	for _, mark := range slices.Sorted(maps.Keys(before)) {
		fmt.Printf("('\\u{%x}', [%s, %s]),\n", mark, quoted(before[mark]), quoted(after[mark]))
	}
	fmt.Println("];")
}
