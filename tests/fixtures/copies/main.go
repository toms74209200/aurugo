package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"

	"fixture/sample"
)

type lists = [][]uint8

func shown(values lists) string {
	text := ""
	for _, value := range values {
		text += fmt.Sprint(numbers(value))
	}
	return text
}

func numbers(values []uint8) []int {
	result := make([]int, len(values))
	for i, value := range values {
		result[i] = int(value)
	}
	return result
}

func list(values []uint8) string {
	return fmt.Sprint(numbers(values))
}

func shownMap(entries map[uint8][]uint8) string {
	texts := []string{}
	for _, key := range slices.Sorted(maps.Keys(entries)) {
		texts = append(texts, fmt.Sprintf("%d:%s", key, list(entries[key])))
	}
	return "{" + strings.Join(texts, " ") + "}"
}

func member(member sample.Member) string {
	return fmt.Sprintf("%d%s", member.Id, list(member.Marks))
}

func members(members []sample.Member) string {
	text := ""
	for _, value := range members {
		text += member(value)
	}
	return text
}

func node(shown sample.Node) string {
	switch shown := shown.(type) {
	case sample.NodeText:
		return fmt.Sprintf("%q", shown.Field0)
	case sample.NodeList:
		text := ""
		for _, inside := range shown.Field0 {
			text += node(inside)
		}
		return "[" + text + "]"
	case sample.NodeTable:
		entry := "none"
		if inside, found := shown.Entries[1]; found {
			entry = node(inside)
		}
		return fmt.Sprintf("{%d %s %d}", len(shown.Entries), entry, shown.Size)
	default:
		return "Leaf"
	}
}

func team(team sample.Team) string {
	plan := ""
	if value, err, isOk := team.Plan.Get(); isOk {
		plan = list(value)
	} else {
		plan = shownMap(err)
	}
	leader := "none"
	if value, some := team.Leader.Get(); some {
		leader = member(value)
	}
	return fmt.Sprintf("%s %s %s %s %s", team.Name, members(team.Members), leader, plan, node(team.Tree))
}

func option(option sample.Option[[]uint8]) string {
	if value, some := option.Get(); some {
		return list(value)
	}
	return "none"
}

func result(result sample.Result[[]uint8, []uint8]) string {
	if value, err, isOk := result.Get(); isOk {
		return "Ok" + list(value)
	} else {
		return "Err" + list(err)
	}
}

func plain(plain sample.Plain) string {
	text := "none"
	if note, some := plain.Note.Get(); some {
		if value, err, isOk := note.Get(); isOk {
			text = fmt.Sprint(value)
		} else {
			text = err
		}
	}
	return fmt.Sprintf("%s %t %s", plain.Name, plain.Shape == sample.ShapeRound, text)
}

func main() {
	type bytes = []uint8
	type table = map[uint8][]uint8
	someone := func(id uint8, marks ...uint8) sample.Member { return sample.Member{Id: id, Marks: marks} }
	tabled := func(entry sample.Node, size uint8) sample.Node {
		return sample.NodeTable{Entries: map[uint8]sample.Node{1: entry, 2: sample.NodeLeaf{}}, Size: size}
	}
	with := func(change func(*sample.Team)) sample.Team {
		first := sample.Team{
			Name:    "a",
			Members: []sample.Member{someone(1, 1, 2), someone(2, 3)},
			Leader:  sample.Some(someone(3, 4)),
			Plan:    sample.Ok[table](bytes{5, 6}),
			Tree:    sample.NodeList{Field0: []sample.Node{sample.NodeLeaf{}, sample.NodeText{Field0: "b"}, tabled(sample.NodeLeaf{}, 1)}},
		}
		change(&first)
		return first
	}
	failed := func(plan table) func(*sample.Team) {
		return func(team *sample.Team) { team.Plan = sample.Err[bytes](plan) }
	}
	teams := func() []sample.Team {
		return []sample.Team{
			with(func(*sample.Team) {}),
			with(func(team *sample.Team) { team.Name = "b" }),
			with(func(team *sample.Team) { team.Members = []sample.Member{someone(1, 1, 2), someone(2, 4)} }),
			with(func(team *sample.Team) { team.Members = []sample.Member{someone(1, 1, 2)} }),
			with(func(team *sample.Team) { team.Leader = sample.None[sample.Member]() }),
			with(func(team *sample.Team) { team.Leader = sample.Some(someone(3)) }),
			with(func(team *sample.Team) { team.Plan = sample.Ok[table](bytes{5}) }),
			with(failed(table{1: {2}})),
			with(failed(table{1: {2}})),
			with(failed(table{1: {3}})),
			with(failed(table{2: {2}})),
			with(func(team *sample.Team) { team.Tree = sample.NodeLeaf{} }),
			with(func(team *sample.Team) { team.Tree = tabled(sample.NodeLeaf{}, 1) }),
		}
	}
	for i, a := range teams() {
		copied := team(sample.ChangedCopy(a))
		fmt.Println("changed_copy", copied, "from", team(a))
		changed := sample.ChangedOriginal(teams()[i])
		fmt.Println("changed_original", team(changed[0]), "|", team(changed[1]))
		moved := sample.ChangedAfterAMove(teams()[i])
		fmt.Println("changed_after_a_move", members(moved[0]), "|", members(moved[1]))
		for _, b := range teams() {
			fmt.Println("is_same_team", sample.IsSameTeam(a, b))
		}
		fmt.Println("is_leaf", sample.IsLeaf(a.Tree))
		fmt.Println("returned_in_condition", sample.ReturnedInCondition(a))
	}
	bare := sample.Team{Name: "a", Leader: sample.None[sample.Member](), Plan: sample.Ok[table](bytes{}), Tree: sample.NodeLeaf{}}
	fmt.Println("returned_in_condition", sample.ReturnedInCondition(bare))
	nodes := []sample.Node{
		sample.NodeLeaf{},
		sample.NodeText{Field0: "a"},
		sample.NodeText{Field0: ""},
		sample.NodeList{},
		sample.NodeList{Field0: []sample.Node{sample.NodeList{Field0: []sample.Node{sample.NodeLeaf{}}}}},
		tabled(sample.NodeLeaf{}, 1),
		tabled(sample.NodeLeaf{}, 2),
		tabled(sample.NodeList{}, 1),
		sample.NodeTable{Size: 1},
	}
	for _, a := range nodes {
		fmt.Println("is_leaf", sample.IsLeaf(a))
		for _, b := range nodes {
			fmt.Println("is_same_node", sample.IsSameNode(a, b))
		}
	}
	values := lists{{}, {1}, {1, 2}, {2, 1}, {1, 2, 3, 4, 5}}
	for _, a := range values {
		l := func() bytes { return append(make(bytes, 0, 10), a...) }
		for _, given := range []sample.Option[bytes]{sample.Some(l()), sample.None[bytes]()} {
			changed := sample.ChangedInsideOptions(given)
			fmt.Println("changed_inside_options", option(changed[0])+option(changed[1]))
			if len(a) == 0 {
				break
			}
		}
		fmt.Println("pushed_beside", shown(sample.PushedBeside(l())))
		fmt.Println("cloned_through_references", list(sample.ClonedThroughReferences(l(), lists{{4}, {5, 6}})))
		copied := sample.OnlyCopied{List: l()}
		fmt.Println("copy_of_only_copied", list(sample.CopyOfOnlyCopied(copied).List)+list(copied.List))
		for _, b := range values {
			fmt.Println("is_same_list", sample.IsSameList(a, b))
			fmt.Println("is_other_list", sample.IsOtherList(a, b))
			fmt.Println("is_same_slice", sample.IsSameSlice(a, b))
			fmt.Println("is_same_slice_and_list", sample.IsSameSliceAndList(a, b, l()))
			fmt.Println("is_list_as_written", sample.IsListAsWritten(lists{a, b}))
			fmt.Println("is_same_option", sample.IsSameOption(sample.Some(a), sample.Some(b)))
			fmt.Println("is_same_result", sample.IsSameResult(sample.Ok[bool](a), sample.Ok[bool](b)))
			fmt.Println("is_only_compared", sample.IsOnlyCompared(sample.OnlyCompared{List: a}, sample.OnlyCompared{List: b}))
			fmt.Println("is_other_nested_map", sample.IsOtherNestedMap(table{1: a}, table{1: b}))
			for kind := range uint8(5) {
				for other := range uint8(5) {
					holding := sample.ClonedHolding(sample.HoldingOf(l(), kind))
					fmt.Println("is_same_holding", sample.IsSameHolding(holding, sample.HoldingOf(b, other)))
				}
			}
		}
		if len(a) == 0 {
			continue
		}
		fmt.Println("repeated", shown(sample.Repeated(l())))
		fmt.Println("repeated_members", members(sample.RepeatedMembers(someone(1, l()...))))
		for _, given := range []sample.Result[bytes, bytes]{sample.Ok[bytes](l()), sample.Err[bytes](l())} {
			changed := sample.ChangedInsideResults(given)
			fmt.Println("changed_inside_results", result(changed[0])+result(changed[1]))
		}
		unchanged := []sample.Member{someone(4, l()...), someone(5, 6)}
		changed := sample.ChangedElementsOfCopies(unchanged)
		fmt.Println("changed_elements_of_copies", shown(changed), "from", members(unchanged))
	}
	none := sample.None[bytes]()
	fmt.Println("is_same_option", sample.IsSameOption(none, none))
	fmt.Println("is_same_option", sample.IsSameOption(none, sample.Some(bytes{})))
	fmt.Println("is_same_result", sample.IsSameResult(sample.Err[bytes](true), sample.Err[bytes](true)))
	fmt.Println("is_same_result", sample.IsSameResult(sample.Err[bytes](true), sample.Err[bytes](false)))
	fmt.Println("is_same_result", sample.IsSameResult(sample.Err[bytes](true), sample.Ok[bool](bytes{})))
	for _, a := range []uint8{0, 1, 5} {
		fmt.Println("collected", shown(sample.Collected(a)))
		fmt.Println("moved_in_turn", shown(sample.MovedInTurn(a)))
		for _, b := range []bool{false, true} {
			fmt.Println("cloned_scalars", plain(sample.ClonedScalars(a, b, "c", "d")))
			c, d := sample.ClonedScalars(a, true, "c", "d"), sample.ClonedScalars(a, b, "c", "d")
			fmt.Println("is_same_plain", sample.IsSamePlain(c, d))
		}
	}
	for _, a := range []table{{}, {1: {4, 5}}, {0: {}, 1: {}, 2: {3}}} {
		text := ""
		for _, entries := range sample.ChangedMaps(a) {
			text += shownMap(entries)
		}
		fmt.Println("changed_maps", text)
	}
	entries := []map[uint8]uint8{nil, {1: 0}, {2: 0}, {1: 0, 2: 0}, {2: 0, 1: 0}}
	for _, a := range entries {
		for _, b := range entries {
			fmt.Println("is_same_map", sample.IsSameMap(a, b))
		}
	}
	borrowing := sample.Borrowing{List: bytes{1, 2}, Part: bytes{3}, More: []string{"a"}}
	for _, other := range []sample.Borrowing{
		{List: bytes{1, 2}, Part: bytes{3}, More: []string{"a"}},
		{List: bytes{1, 2}, Part: bytes{}, More: []string{"a"}},
		{List: bytes{1, 2}, Part: bytes{3}, More: []string{"b"}},
	} {
		fmt.Println("is_same_borrowing", sample.IsSameBorrowing(borrowing, other))
	}
	copied := sample.ClonedBorrowing(borrowing)
	fmt.Println("cloned_borrowing", strings.Join(copied.More, ""), strings.Join(borrowing.More, ""))
	holding := sample.HoldingTwo{Left: sample.Err[uint8](bytes{1}), Right: sample.Ok[uint8](bytes{})}
	fmt.Println("is_same_holding", sample.IsSameHolding(holding, sample.ClonedHolding(holding)))
}
