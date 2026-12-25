use std::collections::HashMap;

#[derive(Clone, PartialEq)]
pub enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Negative(Box<Expr>),
    Let { name: String, value: Box<Expr>, body: Box<Expr> },
    Name(String),
    Sum(Vec<Expr>),
}

pub fn eval(expr: &Expr, names: &HashMap<String, i32>) -> i32 {
    match expr {
        Expr::Number(n) => *n,
        Expr::Add(left, right) => eval(left, names) + eval(right, names),
        Expr::Negative(inside) => -eval(inside, names),
        Expr::Let { name, value, body } => {
            let mut inner = names.clone();
            inner.insert(name.clone(), eval(value, names));
            eval(body, &inner)
        }
        Expr::Name(name) => match names.get(name) {
            Some(value) => *value,
            None => 0,
        },
        Expr::Sum(parts) => {
            let mut sum = 0;
            for part in parts {
                sum += eval(part, names);
            }
            sum
        }
    }
}

pub fn show(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => format!("{n}"),
        Expr::Add(left, right) => match &**right {
            Expr::Negative(inside) => format!("({} - {})", show(left), show(inside)),
            _ => format!("({} + {})", show(left), show(right)),
        },
        Expr::Negative(inside) if matches!(**inside, Expr::Number(_)) => format!("-{}", show(inside)),
        Expr::Negative(inside) => format!("-({})", show(inside)),
        Expr::Let { name, value, body } => format!("let {name} = {} in {}", show(value), show(body)),
        Expr::Name(name) => name.clone(),
        Expr::Sum(parts) => {
            let mut text = "sum".to_string();
            for part in parts {
                text += &format!(" {}", show(part));
            }
            text
        }
    }
}

pub fn simplify(expr: &mut Expr) {
    match expr {
        Expr::Add(left, right) => {
            simplify(left);
            simplify(right);
            if **left == Expr::Number(0) {
                *expr = (**right).clone();
            }
        }
        Expr::Negative(inside) => {
            simplify(inside);
            if let Expr::Number(n) = &mut **inside {
                *n = -*n;
                *expr = Expr::Number(*n);
            }
        }
        Expr::Let { name, value, body } => {
            name.push('_');
            simplify(value);
            simplify(body);
        }
        Expr::Sum(parts) => {
            let mut index = 0;
            while index < parts.len() {
                simplify(&mut parts[index]);
                index += 1;
            }
        }
        Expr::Number(_) | Expr::Name(_) => {}
    }
}

pub fn doubled(expr: Expr) -> Expr {
    match expr {
        Expr::Number(n) => Expr::Number(n * 2),
        Expr::Add(left, right) => Expr::Add(Box::new(doubled(*left)), Box::new(doubled(*right))),
        Expr::Let { value, .. } => *value,
        other => Expr::Add(Box::new(other.clone()), Box::new(other)),
    }
}

pub fn made(a: i32) -> Expr {
    let number = Expr::Number(a % 2);
    let name = Expr::Name("x".to_string());
    match a {
        0 => number,
        1 => Expr::Negative(Box::new(number)),
        2 | 3 => Expr::Add(Box::new(number), Box::new(made(a - 1))),
        4 => Expr::Let { name: "x".to_string(), value: Box::new(made(3)), body: Box::new(Expr::Add(Box::new(name.clone()), Box::new(name))) },
        _ => Expr::Sum(vec![made(a - 1), made(a - 2), name]),
    }
}

pub fn exprs(a: i32) -> String {
    let expr = made(a);
    let mut other = expr.clone();
    simplify(&mut other);
    let names = HashMap::new();
    let is_same = expr == other;
    let text = format!("{} = {}; {} = {}", show(&expr), eval(&expr, &names), show(&other), eval(&other, &names));
    format!("{text}; {is_same} {} {}", expr == made(a), show(&doubled(expr)))
}

#[derive(Clone, PartialEq)]
pub struct Node {
    pub value: i32,
    pub next: Option<Box<Node>>,
}

pub fn list(length: i32) -> Option<Box<Node>> {
    let mut first = None;
    for value in 0..length {
        first = Some(Box::new(Node { value, next: first }));
    }
    first
}

pub fn sum(node: &Node) -> i32 {
    match &node.next {
        Some(next) => node.value % 7 + sum(next),
        None => node.value,
    }
}

fn values(list: &Option<Box<Node>>) -> String {
    let mut text = String::new();
    let mut current = list;
    while let Some(node) = current {
        text += &format!("{},", node.value);
        current = &node.next;
    }
    text
}

fn append(list: &mut Option<Box<Node>>, value: i32) {
    let mut current = list;
    while let Some(node) = current {
        current = &mut node.next;
    }
    *current = Some(Box::new(Node { value, next: None }));
}

fn insert(list: &mut Option<Box<Node>>, value: i32) {
    match list {
        Some(node) if node.value > value => insert(&mut node.next, value),
        Some(node) => node.next = Some(Box::new(Node { value, next: node.next.clone() })),
        None => *list = Some(Box::new(Node { value, next: None })),
    }
}

fn reversed(list: Option<Box<Node>>) -> Option<Box<Node>> {
    let mut current = list;
    let mut done = None;
    while let Some(mut node) = current {
        current = node.next;
        node.next = done;
        done = Some(node);
    }
    done
}

pub fn lists(a: i32) -> String {
    let first = list(a);
    let mut second = first.clone();
    append(&mut second, 10);
    insert(&mut second, a / 2);
    let third = reversed(second.clone());
    let is_same = reversed(third.clone()) == second;
    format!("{} {} {} {is_same} {}", values(&first), values(&second), values(&third), first == second)
}

pub fn deep(length: i32) -> String {
    let Some(mut first) = list(length) else {
        return "empty".to_string();
    };
    let second = first.clone();
    let before = first == second;
    first.value = 0;
    format!("{} {} {before} {}", sum(&first), sum(&second), first == second)
}

#[derive(Clone, PartialEq, Default)]
pub struct Tree<T> {
    pub value: T,
    pub left: Option<Box<Tree<T>>>,
    pub right: Option<Box<Tree<T>>>,
}

impl<T: Clone + PartialOrd> Tree<T> {
    pub fn insert(&mut self, value: T) {
        let side = if value < self.value { &mut self.left } else { &mut self.right };
        match side {
            Some(tree) => tree.insert(value),
            None => *side = Some(Box::new(Tree { value, left: None, right: None })),
        }
    }

    pub fn depth(&self) -> usize {
        let of = |side: &Option<Box<Tree<T>>>| match side {
            Some(tree) => tree.depth(),
            None => 0,
        };
        let left = of(&self.left);
        let right = of(&self.right);
        1 + if left > right { left } else { right }
    }

    pub fn collect(&self, into: &mut Vec<T>) {
        if let Some(left) = &self.left {
            left.collect(into);
        }
        into.push(self.value.clone());
        if let Some(right) = &self.right {
            right.collect(into);
        }
    }
}

pub fn trees(a: i32) -> String {
    let mut tree = Tree { value: a, left: None, right: None };
    for value in vec![4, 1, 7, a + 1, 3] {
        tree.insert(value);
    }
    let copy = tree.clone();
    tree.insert(100);
    let mut found = Vec::new();
    copy.collect(&mut found);
    let mut text = String::new();
    for value in found {
        text += &format!("{value},");
    }
    let empty: Tree<bool> = Tree::default();
    format!("{text} {} {} {} {}", tree.depth(), tree == copy, copy == copy.clone(), empty.value)
}

#[derive(Clone, PartialEq, Default)]
pub struct Folder {
    pub files: i32,
    pub folders: Vec<Folder>,
    pub named: HashMap<String, Folder>,
    pub link: Link<Folder>,
}

#[derive(Clone, PartialEq, Default)]
pub struct Link<T> {
    pub to: Option<Box<T>>,
}

fn files(folder: &Folder) -> i32 {
    let mut count = folder.files;
    for inside in &folder.folders {
        count += files(inside);
    }
    if let Some(inside) = folder.named.get("a") {
        count += files(inside) * 10;
    }
    if let Some(linked) = &folder.link.to {
        count += files(linked) * 100;
    }
    count
}

pub fn folders(a: i32) -> String {
    let mut folder = Folder { files: a, ..Default::default() };
    folder.folders.push(folder.clone());
    folder.named.insert("a".to_string(), folder.clone());
    folder.link = Link { to: Some(Box::new(folder.clone())) };
    let copy = folder.clone();
    folder.folders[0].files += 1;
    if a > 3 {
        folder.link = Link { to: Some(Box::new(Folder { files: 1, ..copy.clone() })) };
    }
    format!("{} {} {}", files(&folder), files(&copy), folder == copy)
}

#[derive(Clone, PartialEq)]
pub enum Statement {
    Print(Value),
    Repeat(i32, Box<Block>),
}

#[derive(Clone, PartialEq)]
pub struct Block {
    pub first: Statement,
    pub others: Vec<Statement>,
}

#[derive(Clone, PartialEq)]
pub enum Value {
    Text(String),
    Of((Box<Block>, i32)),
}

fn run(block: &Block) -> String {
    let mut text = one(&block.first);
    for statement in &block.others {
        text += &one(statement);
    }
    text
}

fn one(statement: &Statement) -> String {
    match statement {
        Statement::Print(Value::Text(text)) => text.clone(),
        Statement::Print(Value::Of((block, n))) => format!("[{}{n}]", run(block)),
        Statement::Repeat(count, block) => {
            let mut text = String::new();
            for _ in 0..*count {
                text += &run(block);
            }
            text
        }
    }
}

pub fn blocks(a: i32) -> String {
    let print = Statement::Print(Value::Text(format!("{a}")));
    let inner = Block { first: print.clone(), others: vec![print] };
    let mut outer = Block {
        first: Statement::Repeat(a % 3, Box::new(inner.clone())),
        others: vec![Statement::Print(Value::Of((Box::new(inner), a)))],
    };
    let copy = outer.clone();
    if let Statement::Print(Value::Of((block, n))) = &mut outer.others[0] {
        *n += 1;
        block.others.clear();
    }
    format!("{} {} {}", run(&outer), run(&copy), outer == copy)
}

#[derive(Clone)]
pub struct Scope<'a> {
    pub name: &'a str,
    pub value: i32,
    pub outer: Option<Box<Scope<'a>>>,
    pub used: Option<&'a Scope<'a>>,
}

fn found(scope: &Scope, name: &str) -> i32 {
    if scope.name == name {
        return scope.value;
    }
    match (&scope.outer, scope.used) {
        (Some(outer), _) => found(outer, name),
        (None, Some(used)) => found(used, name),
        (None, None) => -1,
    }
}

pub fn scopes(a: i32) -> String {
    let first = Scope { name: "a", value: a, outer: None, used: None };
    let second = Scope { name: "b", value: a + 1, outer: Some(Box::new(first.clone())), used: None };
    let third = Scope { name: "c", value: a + 2, outer: None, used: Some(&second) };
    format!("{} {} {} {}", found(&third, "a"), found(&third, "b"), found(&first, "b"), found(&third, "d"))
}
