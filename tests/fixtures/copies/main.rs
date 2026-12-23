mod sample;

use std::collections::HashMap;

use sample::{Borrowing, Holding, Member, Node, OnlyCompared, OnlyCopied, Plain, Shape, Team};

fn list(values: &[u8]) -> String {
    let values: Vec<String> = values.iter().map(u8::to_string).collect();
    format!("[{}]", values.join(" "))
}

fn lists(values: &[Vec<u8>]) -> String {
    values.iter().map(|value| list(value)).collect()
}

fn map(entries: &HashMap<u8, Vec<u8>>) -> String {
    let mut keys: Vec<&u8> = entries.keys().collect();
    keys.sort();
    let entries: Vec<String> = keys.iter().map(|key| format!("{key}:{}", list(&entries[key]))).collect();
    format!("{{{}}}", entries.join(" "))
}

fn member(member: &Member) -> String {
    format!("{}{}", member.id, list(&member.marks))
}

fn members(members: &[Member]) -> String {
    members.iter().map(member).collect()
}

fn node(shown: &Node) -> String {
    match shown {
        Node::Leaf => "Leaf".to_string(),
        Node::Text(text) => format!("{text:?}"),
        Node::List(nodes) => format!("[{}]", nodes.iter().map(node).collect::<String>()),
        Node::Table { entries, size } => {
            let entry = entries.get(&1).map_or("none".to_string(), node);
            format!("{{{} {entry} {size}}}", entries.len())
        }
    }
}

fn team(team: &Team) -> String {
    let plan = match &team.plan {
        Ok(plan) => list(plan),
        Err(plan) => map(plan),
    };
    let leader = team.leader.as_ref().map_or("none".to_string(), member);
    format!("{} {} {leader} {plan} {}", team.name, members(&team.members), node(&team.tree))
}

fn option(option: &Option<Vec<u8>>) -> String {
    option.as_ref().map_or("none".to_string(), |value| list(value))
}

fn result(result: &Result<Vec<u8>, Vec<u8>>) -> String {
    match result {
        Ok(value) => format!("Ok{}", list(value)),
        Err(value) => format!("Err{}", list(value)),
    }
}

fn plain(plain: &Plain) -> String {
    let note = match &plain.note {
        None => "none".to_string(),
        Some(Ok(note)) => note.to_string(),
        Some(Err(note)) => note.clone(),
    };
    format!("{} {} {note}", plain.name, plain.shape == Shape::Round)
}

fn main() {
    let someone = |id, marks: &[u8]| Member { id, marks: marks.to_vec() };
    let table = |entry: Node, size| Node::Table { entries: HashMap::from([(1, entry), (2, Node::Leaf)]), size };
    let first = || Team {
        name: "a".to_string(),
        members: vec![someone(1, &[1, 2]), someone(2, &[3])],
        leader: Some(someone(3, &[4])),
        plan: Ok(vec![5, 6]),
        tree: Node::List(vec![Node::Leaf, Node::Text("b".to_string()), table(Node::Leaf, 1)]),
    };
    let teams = [
        first(),
        Team { name: "b".to_string(), ..first() },
        Team { members: vec![someone(1, &[1, 2]), someone(2, &[4])], ..first() },
        Team { members: vec![someone(1, &[1, 2])], ..first() },
        Team { leader: None, ..first() },
        Team { leader: Some(someone(3, &[])), ..first() },
        Team { plan: Ok(vec![5]), ..first() },
        Team { plan: Err(HashMap::from([(1, vec![2])])), ..first() },
        Team { plan: Err(HashMap::from([(1, vec![2])])), ..first() },
        Team { plan: Err(HashMap::from([(1, vec![3])])), ..first() },
        Team { plan: Err(HashMap::from([(2, vec![2])])), ..first() },
        Team { tree: Node::Leaf, ..first() },
        Team { tree: table(Node::Leaf, 1), ..first() },
    ];
    for a in &teams {
        println!("changed_copy {} from {}", team(&sample::changed_copy(a)), team(a));
        let changed: Vec<String> = sample::changed_original(a.clone()).iter().map(team).collect();
        println!("changed_original {}", changed.join(" | "));
        let moved: Vec<String> = sample::changed_after_a_move(a.clone()).iter().map(|a| members(a)).collect();
        println!("changed_after_a_move {}", moved.join(" | "));
        for b in &teams {
            println!("is_same_team {}", sample::is_same_team(a, b));
        }
        println!("is_leaf {}", sample::is_leaf(a.tree.clone()));
        println!("returned_in_condition {}", sample::returned_in_condition(a));
    }
    let bare = Team { name: "a".to_string(), members: vec![], leader: None, plan: Ok(vec![]), tree: Node::Leaf };
    println!("returned_in_condition {}", sample::returned_in_condition(&bare));
    let nodes = [
        Node::Leaf,
        Node::Text("a".to_string()),
        Node::Text(String::new()),
        Node::List(vec![]),
        Node::List(vec![Node::List(vec![Node::Leaf])]),
        table(Node::Leaf, 1),
        table(Node::Leaf, 2),
        table(Node::List(vec![]), 1),
        Node::Table { entries: HashMap::new(), size: 1 },
    ];
    for a in &nodes {
        println!("is_leaf {}", sample::is_leaf(a.clone()));
        for b in &nodes {
            println!("is_same_node {}", sample::is_same_node(a, b));
        }
    }
    let values = [vec![], vec![1], vec![1, 2], vec![2, 1], vec![1, 2, 3, 4, 5]];
    for a in &values {
        for changed in [
            sample::changed_inside_options(Some(a.clone())),
            sample::changed_inside_options(None),
        ] {
            println!("changed_inside_options {}{}", option(&changed[0]), option(&changed[1]));
            if a.is_empty() {
                break;
            }
        }
        println!("pushed_beside {}", lists(&sample::pushed_beside(a.clone())));
        println!("cloned_through_references {}", list(&sample::cloned_through_references(a, &[&vec![4], &vec![5, 6]])));
        let copied = OnlyCopied { list: a.clone() };
        println!("copy_of_only_copied {}{}", list(&sample::copy_of_only_copied(&copied).list), list(&copied.list));
        for b in &values {
            println!("is_same_list {}", sample::is_same_list(a, b));
            println!("is_other_list {}", sample::is_other_list(a.clone(), b.clone()));
            println!("is_same_slice {}", sample::is_same_slice(a, b));
            println!("is_same_slice_and_list {}", sample::is_same_slice_and_list(a, b, a.clone()));
            println!("is_list_as_written {}", sample::is_list_as_written(&vec![a.clone(), b.clone()]));
            println!("is_same_option {}", sample::is_same_option(&Some(a.clone()), &Some(b.clone())));
            println!("is_same_result {}", sample::is_same_result(&Ok(a.clone()), &Ok(b.clone())));
            let [c, d] = [a, b].map(|list| OnlyCompared { list: list.clone() });
            println!("is_only_compared {}", sample::is_only_compared(&c, &d));
            let maps = [a, b].map(|list| HashMap::from([(1, list.clone())]));
            println!("is_other_nested_map {}", sample::is_other_nested_map(&maps[0], &maps[1]));
            for kind in 0..5 {
                for other in 0..5 {
                    let holding = sample::holding_of(a.clone(), kind);
                    let holding = sample::cloned_holding(&holding);
                    let is_same = sample::is_same_holding(&holding, &sample::holding_of(b.clone(), other));
                    println!("is_same_holding {is_same}");
                }
            }
        }
        if a.is_empty() {
            continue;
        }
        println!("repeated {}", lists(&sample::repeated(a.clone())));
        println!("repeated_members {}", members(&sample::repeated_members(someone(1, a))));
        for changed in [Ok(a.clone()), Err(a.clone())] {
            let changed = sample::changed_inside_results(changed);
            println!("changed_inside_results {}{}", result(&changed[0]), result(&changed[1]));
        }
        let unchanged = vec![someone(4, a), someone(5, &[6])];
        let changed = sample::changed_elements_of_copies(&unchanged);
        println!("changed_elements_of_copies {} from {}", lists(&changed), members(&unchanged));
    }
    println!("is_same_option {}", sample::is_same_option(&None, &None));
    println!("is_same_option {}", sample::is_same_option(&None, &Some(vec![])));
    println!("is_same_result {}", sample::is_same_result(&Err(true), &Err(true)));
    println!("is_same_result {}", sample::is_same_result(&Err(true), &Err(false)));
    println!("is_same_result {}", sample::is_same_result(&Err(true), &Ok(vec![])));
    for a in [0, 1, 5] {
        println!("collected {}", lists(&sample::collected(a)));
        println!("moved_in_turn {}", lists(&sample::moved_in_turn(a)));
        for b in [false, true] {
            println!("cloned_scalars {}", plain(&sample::cloned_scalars(a, b, "c", &"d".to_string())));
            let [c, d] = [true, b].map(|b| sample::cloned_scalars(a, b, "c", &"d".to_string()));
            println!("is_same_plain {}", sample::is_same_plain(&c, &d));
        }
    }
    for a in [
        HashMap::new(),
        HashMap::from([(1, vec![4, 5])]),
        HashMap::from([(0, vec![]), (1, vec![]), (2, vec![3])]),
    ] {
        let changed: String = sample::changed_maps(a).iter().map(map).collect();
        println!("changed_maps {changed}");
    }
    let maps = [
        HashMap::new(),
        HashMap::from([(1, 0)]),
        HashMap::from([(2, 0)]),
        HashMap::from([(1, 0), (2, 0)]),
        HashMap::from([(2, 0), (1, 0)]),
    ];
    for a in &maps {
        for b in &maps {
            println!("is_same_map {}", sample::is_same_map(a, b));
        }
    }
    let list: &'static Vec<u8> = Box::leak(Box::new(vec![1, 2]));
    let other: &'static Vec<u8> = Box::leak(Box::new(vec![1, 2]));
    let borrowing = Borrowing { list, part: &[3], more: vec!["a"] };
    for other in [
        Borrowing { list: other, part: &[3], more: vec!["a"] },
        Borrowing { list, part: &[], more: vec!["a"] },
        Borrowing { list, part: &[3], more: vec!["b"] },
    ] {
        println!("is_same_borrowing {}", sample::is_same_borrowing(&borrowing, &other));
    }
    let copied = sample::cloned_borrowing(&borrowing);
    println!("cloned_borrowing {} {}", copied.more.concat(), borrowing.more.concat());
    let holding = Holding::Two { left: Err(vec![1]), right: Ok(vec![]) };
    println!("is_same_holding {}", sample::is_same_holding(&holding, &sample::cloned_holding(&holding)));
}
