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

func escaped(text string) string {
	escapes := ""
	for _, r := range text {
		escapes += fmt.Sprintf("\\u{%x}", r)
	}
	return escapes
}

func main() {
	first, last := []rune{}, []rune{}
	respelled, normal := []rune{}, []rune{}
	before, after := map[rune][]rune{}, map[rune][]rune{}
	rewritten := map[string]string{}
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
		if len(last) > 0 && last[len(last)-1] == r-1 {
			last[len(last)-1] = r
		} else {
			first, last = append(first, r), append(last, r)
		}
		if unicode.Is(unicode.Hangul, r) {
			continue
		}
		for at, mark := range parts[1:] {
			others := slices.Delete(slices.Clone(parts), at+1, at+2)
			letter := []rune(norm.NFC.String(string(others)))
			if norm.NFD.String(string(letter)+string(mark)) != string(parts) {
				continue
			}
			if len(letter) > 1 {
				waiting := string(letter[1:])
				rewritten[waiting+string(mark)] = string(mark) + waiting
			} else if !slices.Contains(after[mark], r) {
				before[mark] = append(before[mark], letter[0])
				after[mark] = append(after[mark], r)
			}
		}
	}

	isNoMark := func(r rune) bool { return before[r] == nil }
	for r := range rune(unicode.MaxRune + 1) {
		parts := []rune(norm.NFD.String(string(r)))
		if parts[0] != r && !slices.ContainsFunc(parts, isNoMark) {
			rewritten[string(r)] = string(parts)
		}
	}

	blankWithoutProperty := []rune{'\u2800', '\U00013441', '\U00013442', '\U0001d159'}
	from, to := []rune{}, []rune{}
	for r := range rune(unicode.MaxRune + 1) {
		isInvisible := unicode.In(r, unicode.White_Space, unicode.Cc, unicode.Cf,
			unicode.Other_Default_Ignorable_Code_Point, unicode.Variation_Selector,
			unicode.Noncharacter_Code_Point)
		isVisibleFormat := unicode.Is(unicode.Prepended_Concatenation_Mark, r)
		if r == ' ' || isVisibleFormat || !isInvisible && !slices.Contains(blankWithoutProperty, r) {
			continue
		}
		if len(to) > 0 && to[len(to)-1] == r-1 {
			to[len(to)-1] = r
		} else {
			from, to = append(from, r), append(to, r)
		}
	}

	fmt.Print("use std::ops::RangeInclusive;\n\n")
	fmt.Printf("pub(super) const INVISIBLE: [RangeInclusive<char>; %d] = [\n", len(from))
	for at := range from {
		fmt.Printf("'\\u{%x}'..='\\u{%x}',\n", from[at], to[at])
	}
	fmt.Print("];\n\n")
	fmt.Printf("pub(super) const LETTERS: [&str; 2] = [%s, %s];\n\n", quoted(first), quoted(last))
	fmt.Printf("pub(super) const RESPELLED: [&str; 2] = [%s, %s];\n\n", quoted(respelled), quoted(normal))
	fmt.Printf("pub(super) const REWRITTEN: [(&str, &str); %d] = [\n", len(rewritten))
	for _, written := range slices.Sorted(maps.Keys(rewritten)) {
		fmt.Printf("(\"%s\", \"%s\"),\n", escaped(written), escaped(rewritten[written]))
	}
	fmt.Print("];\n\n")
	fmt.Printf("pub(super) const COMPOSED: [(char, [&str; 2]); %d] = [\n", len(before))
	for _, mark := range slices.Sorted(maps.Keys(before)) {
		fmt.Printf("('\\u{%x}', [%s, %s]),\n", mark, quoted(before[mark]), quoted(after[mark]))
	}
	fmt.Println("];")
}
