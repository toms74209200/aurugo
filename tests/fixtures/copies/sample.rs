use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Leaf,
    Text(String),
    List(Vec<Node>),
    Table { entries: HashMap<u8, Node>, size: u8 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub name: String,
    pub members: Vec<Member>,
    pub leader: Option<Member>,
    pub plan: Result<Vec<u8>, HashMap<u8, Vec<u8>>>,
    pub tree: Node,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    pub id: u8,
    pub marks: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Round,
    Square,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plain {
    pub name: String,
    pub shape: Shape,
    pub note: Option<Result<u8, String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Borrowing {
    pub list: &'static Vec<u8>,
    pub part: &'static [u8],
    pub more: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Holding {
    One(Option<Vec<u8>>, u8),
    Two { left: Result<u8, Vec<u8>>, right: Result<Vec<u8>, u8> },
    Nothing(),
}

#[derive(Debug, PartialEq)]
pub struct OnlyCompared {
    pub list: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct OnlyCopied {
    pub list: Vec<u8>,
}

pub fn changed_copy(a: &Team) -> Team {
    let mut b = a.clone();
    b.name = "copy".to_string();
    b.members.push(Member { id: 9, marks: vec![] });
    b.members[0].marks.push(7);
    b.members[0].marks[0] = 8;
    b
}

pub fn changed_original(a: Team) -> Vec<Team> {
    let mut b = a;
    let c = b.clone();
    b.members[0].marks[0] = 100;
    b.members.pop();
    b.members.push(Member { id: 1, marks: vec![1] });
    vec![b, c]
}

pub fn changed_after_a_move(a: Team) -> Vec<Vec<Member>> {
    let mut b = a;
    let mut members = b.members;
    b.members = members.clone();
    members[0].marks.push(3);
    b.members[0].marks.push(4);
    members.push(Member { id: 5, marks: vec![] });
    b.members.push(Member { id: 6, marks: vec![] });
    vec![members, b.members]
}

pub fn changed_inside_options(a: Option<Vec<u8>>) -> Vec<Option<Vec<u8>>> {
    let b = a.clone();
    let changed = match a {
        Some(c) => {
            let mut d = c;
            d.push(1);
            d[0] = 50;
            Some(d)
        }
        None => Some(vec![]),
    };
    vec![b, changed]
}

pub fn changed_inside_results(a: Result<Vec<u8>, Vec<u8>>) -> Vec<Result<Vec<u8>, Vec<u8>>> {
    let b = a.clone();
    let changed = match a {
        Ok(c) => {
            let mut d = c;
            d.push(1);
            d[0] = 50;
            Err(d)
        }
        Err(c) => {
            let mut d = c;
            d.push(2);
            d[0] = 60;
            Ok(d)
        }
    };
    vec![b, changed]
}

pub fn repeated(a: Vec<u8>) -> Vec<Vec<u8>> {
    let mut b = vec![a; 3];
    b[0].push(1);
    b[1].push(2);
    b[2][0] = 3;
    b
}

pub fn repeated_members(a: Member) -> Vec<Member> {
    let mut b = vec![a; 2];
    b[0].marks[0] = 3;
    b[1].marks.push(3);
    b
}

pub fn pushed_beside(a: Vec<u8>) -> Vec<Vec<u8>> {
    let mut b = a;
    b.push(1);
    b.push(2);
    b.push(3);
    b.pop();
    let mut c = b.clone();
    b.push(4);
    c.push(5);
    let mut d = b.clone();
    d.pop();
    d.push(6);
    b.push(7);
    vec![b, c, d]
}

pub fn collected(a: u8) -> Vec<Vec<u8>> {
    let mut row = Vec::new();
    let mut rows = Vec::new();
    for b in 0..a {
        row.push(b);
        rows.push(row.clone());
    }
    row.clear();
    row.push(9);
    rows.push(row);
    rows
}

pub fn moved_in_turn(a: u8) -> Vec<Vec<u8>> {
    let mut row = Vec::new();
    let mut rows = Vec::new();
    for b in 0..a {
        row.push(b);
        if b % 2 == 1 {
            rows.push(row);
            row = Vec::new();
        }
    }
    rows.push(row);
    rows
}

pub fn changed_maps(a: HashMap<u8, Vec<u8>>) -> Vec<HashMap<u8, Vec<u8>>> {
    let mut b = a;
    let mut c = b.clone();
    let mut d = match b.remove(&1) {
        Some(e) => e,
        None => vec![],
    };
    d.push(1);
    b.insert(1, d.clone());
    d.push(2);
    b.insert(2, d);
    c.insert(3, vec![]);
    vec![b, c]
}

pub fn changed_elements_of_copies(a: &Vec<Member>) -> Vec<Vec<u8>> {
    let mut lists = Vec::new();
    for member in a {
        let mut marks = member.marks.clone();
        marks.push(member.id);
        lists.push(marks);
    }
    for mut member in a.clone() {
        member.marks[0] = 1;
        member.marks.push(2);
        lists.push(member.marks);
    }
    lists
}

pub fn cloned_through_references(a: &Vec<u8>, b: &[&Vec<u8>]) -> Vec<u8> {
    let mut c = a.clone();
    c.push(1);
    let d = b.clone();
    for e in d {
        let f = e.clone();
        let mut g = f.clone();
        g.push(2);
        c.push(g[0]);
    }
    c
}

pub fn cloned_scalars(a: u8, b: bool, c: &str, d: &String) -> Plain {
    let e = a.clone();
    Plain {
        name: d.clone(),
        shape: if b.clone() { Shape::Round.clone() } else { Shape::Square },
        note: if e > 1 { Some(Ok(e)) } else { Some(Err(c.clone().to_string())) },
    }
}

pub fn copy_of_only_copied(a: &OnlyCopied) -> OnlyCopied {
    let mut b = a.clone();
    b.list.push(1);
    b
}

pub fn is_same_list(a: &Vec<u8>, b: &Vec<u8>) -> bool {
    a == b
}

pub fn is_other_list(a: Vec<u8>, b: Vec<u8>) -> bool {
    a != b
}

pub fn is_same_slice(a: &[u8], b: &[u8]) -> bool {
    a == b
}

pub fn is_same_slice_and_list(a: &[u8], b: &Vec<u8>, c: Vec<u8>) -> bool {
    a == b && b == a && a == c || c == a
}

pub fn is_list_as_written(a: &Vec<Vec<u8>>) -> bool {
    *a == vec![vec![1, 2], vec![]]
}

pub fn is_same_map(a: &HashMap<u8, u8>, b: &HashMap<u8, u8>) -> bool {
    a == b
}

pub fn is_other_nested_map(a: &HashMap<u8, Vec<u8>>, b: &HashMap<u8, Vec<u8>>) -> bool {
    a != b
}

pub fn is_same_option(a: &Option<Vec<u8>>, b: &Option<Vec<u8>>) -> bool {
    a == b
}

pub fn is_same_result(a: &Result<Vec<u8>, bool>, b: &Result<Vec<u8>, bool>) -> bool {
    a == b
}

pub fn is_same_team(a: &Team, b: &Team) -> bool {
    a == b
}

pub fn is_same_node(a: &Node, b: &Node) -> bool {
    a == b
}

pub fn is_leaf(a: Node) -> bool {
    a == Node::Leaf || Node::List(vec![]) == a || a == Node::Text("a".to_string())
}

pub fn is_same_plain(a: &Plain, b: &Plain) -> bool {
    a == b
}

pub fn is_same_borrowing(a: &Borrowing, b: &Borrowing) -> bool {
    a == b
}

pub fn cloned_borrowing(a: &Borrowing) -> Borrowing {
    let mut b = a.clone();
    b.more.push("more");
    b
}

pub fn is_same_holding(a: &Holding, b: &Holding) -> bool {
    a == b
}

pub fn cloned_holding(a: &Holding) -> Holding {
    a.clone()
}

pub fn holding_of(a: Vec<u8>, b: u8) -> Holding {
    match b {
        0 => Holding::Nothing(),
        1 => Holding::One(None, b),
        2 => Holding::One(Some(a), b),
        3 => Holding::Two { left: Ok(b), right: Err(b) },
        _ => Holding::Two { left: Err(a.clone()), right: Ok(a) },
    }
}

pub fn is_only_compared(a: &OnlyCompared, b: &OnlyCompared) -> bool {
    a == b
}

pub fn returned_in_condition(a: &Team) -> u8 {
    if *a == (Team { name: "a".to_string(), members: vec![], leader: None, plan: Ok(vec![]), tree: Node::Leaf }) {
        1
    } else {
        2
    }
}
