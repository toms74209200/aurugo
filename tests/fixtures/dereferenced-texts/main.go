package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	texts := []string{"", "a", "é値"}
	for i, a := range texts {
		fmt.Println("length", i, sample.Length(a))
		fmt.Println("is_empty", i, sample.IsEmpty(a))
		fmt.Println("owned", i, sample.Owned(a) == a)
		fmt.Println("of_string", i, sample.OfString(a))
		fmt.Println("of_borrowed_string", i, sample.OfBorrowedString(a))
		fmt.Println("of_element", i, sample.OfElement(texts, uint(i)))
	}
	fmt.Println("of_element", 3, sample.OfElement(texts, 3))
}
