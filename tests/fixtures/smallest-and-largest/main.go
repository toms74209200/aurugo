package main

import (
	"fmt"

	"fixture/sample"
)

func main() {
	numbers := []uint32{3, 1, 4, 2, 4, 1}
	names := []string{"bo", "é", "al"}
	shapes := []sample.Shape{sample.ShapeLine{Field0: 2}, sample.ShapeDot{}, sample.ShapeLine{Field0: 2}}
	sample.Values(numbers, []int64{-7, 7, 0}, "a é値 bc", names)
	sample.Values(nil, nil, "", nil)
	sample.Keys(numbers, []int64{-7, 7, 0}, "a é値 bc", shapes)
	sample.Keys(nil, nil, "", nil)
	users := []sample.User{{Name: "bo", Age: 5}, {Name: "al", Age: 5}, {Name: "cy", Age: 2}}
	oldest, _ := sample.Oldest(users).Get()
	fmt.Println(oldest.Name)
	_, some := sample.Oldest(nil).Get()
	fmt.Println(!some)
	fmt.Println(sample.FirstName(users), sample.FirstName(nil))
	largest, _ := sample.LargestOf(names).Get()
	fmt.Println(largest)
	youngest, _ := sample.LeastBy(users, func(user sample.User) uint32 { return user.Age }).Get()
	fmt.Println(youngest.Name)
	shortest, _ := sample.LeastBy(users, func(user sample.User) int { return len(user.Name) }).Get()
	fmt.Println(shortest.Name)
	moved, _ := sample.Moved(users).Get()
	fmt.Println(moved.Name)
	for length := range len(numbers) + 1 {
		sample.Calls(numbers[:length])
		sample.Borrowed(numbers[:length])
		for _, text := range []string{"", "a", "abc", "abcdefgh"} {
			sample.Ends(numbers[:length], text)
		}
	}
	sample.Nested([][]uint32{{3, 4}, {9}, {1, 7}, {}})
	sample.Nested(nil)
}
