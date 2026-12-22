package main

import (
	"fmt"

	"fixture/sample"
)

func option(option sample.Option[uint8]) string {
	if value, some := option.Get(); some {
		return fmt.Sprintf("Some(%d)", value)
	}
	return "None"
}

func main() {
	one := sample.Leaf(1)
	two := sample.Joined(one, 2, one)
	three := sample.Joined(two, 3, one)
	trees := []sample.Tree{one, two, three, sample.Joined(one, 2, one), sample.Joined(one, 3, two)}
	for _, a := range trees {
		fmt.Println("sum", sample.Sum(a))
		fmt.Println("has_left", sample.HasLeft(a))
		fmt.Println("far_left", option(sample.FarLeft(a)))
		if left, some := sample.Left(a).Get(); some {
			fmt.Printf("left Some(%d)\n", sample.Sum(left))
		} else {
			fmt.Println("left None")
		}
		for _, b := range trees {
			fmt.Println("same", sample.SameTree(a, b), sample.SameLeft(a, b))
		}
	}

	limits := sample.Limits{Least: 7}
	empty := sample.Folder{First: sample.None[sample.File](), Inside: limits}
	file := sample.File{Size: 1, Folder: sample.NewBox(empty), Limits: limits}
	full := sample.Folder{First: sample.Some(file), Inside: sample.Limits{Least: 8}}
	files := []sample.File{file, sample.Moved(file, 2), sample.Moved(file, 1), {Size: 1, Folder: sample.NewBox(full), Limits: limits}}
	for _, a := range files {
		fmt.Println("first_size", option(sample.FirstSize(a)))
		fmt.Println("moved", sample.Moved(a, 3).Limits.Least)
		fmt.Println("same_folder", sample.SameFolder(a, empty), sample.SameFolder(a, full))
		for _, b := range files {
			fmt.Println("same_file", sample.SameFile(a, b))
		}
	}

	tasks := []sample.Task{sample.NewTask(sample.None[sample.Task](), false)}
	for _, isStep := range []bool{false, true, true, false} {
		tasks = append(tasks, sample.NewTask(sample.Some(tasks[len(tasks)-1]), isStep))
	}
	tasks = append(tasks, sample.NewTask(sample.None[sample.Task](), true))
	tasks = append(tasks, sample.NewTask(sample.Some(tasks[0]), false))
	for _, a := range tasks {
		if length, err, ok := sample.Length(a).Get(); ok {
			fmt.Printf("length Ok(%d)\n", length)
		} else {
			fmt.Printf("length Err(%q)\n", err)
		}
		fmt.Println("steps", sample.Steps(a))
		for _, b := range tasks {
			fmt.Println("same_task", sample.SameTask(a, b))
		}
	}
}
