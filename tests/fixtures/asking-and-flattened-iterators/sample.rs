#[derive(Clone, Debug)]
pub struct Tree {
    name: String,
    weight: Option<u32>,
    children: Vec<Tree>,
}

impl Tree {
    pub fn new(name: &str, weight: Option<u32>, children: Vec<Tree>) -> Tree {
        Tree {
            name: name.to_string(),
            weight,
            children,
        }
    }

    fn children(&self) -> &[Tree] {
        &self.children
    }

    fn heaviest(&self) -> Option<&Tree> {
        println!("heaviest of {}", self.name);
        self.children.first()
    }

    fn flatten(&self) -> usize {
        self.children.len()
    }

    fn by_ref(&self) -> &str {
        &self.name
    }
}

fn traced(place: &str, value: i32) -> i32 {
    println!("{place} {value}");
    value
}

fn digit(c: char) -> Option<u32> {
    println!("digit {c}");
    c.to_digit(10)
}

fn show(value: &i32) {
    println!("show {value}");
}

fn letters(word: &str) -> Vec<char> {
    word.chars().collect()
}

pub fn filtered(values: &[i32], text: &str, trees: &[Tree]) {
    let digits: Vec<u32> = text.chars().filter_map(digit).collect();
    println!("{digits:?}");
    let weights: Vec<u32> = trees.iter().filter_map(|tree| tree.weight).collect();
    println!("{weights:?}");
    let pairs = values.iter().enumerate();
    let mut pairs = pairs.filter_map(|(i, &value)| if value > 1 { Some((i, value)) } else { None });
    while let Some((i, value)) = pairs.next() {
        println!("{i} {value}");
    }
    println!("{:?} {:?}", pairs.next(), pairs.next());
    let named = trees.iter().filter_map(|Tree { name, weight, .. }| match weight {
        Some(weight) if *weight > 1 => Some(name),
        _ => None,
    });
    for name in named {
        println!("{name}");
    }
}

pub fn started_and_ended(values: &[i32], pairs: Vec<(i32, bool)>) {
    let below = |value: &i32| traced("below", *value) < 3;
    println!("{:?}", values.iter().copied().skip_while(below).collect::<Vec<_>>());
    println!("{:?}", values.iter().copied().take_while(below).collect::<Vec<_>>());
    println!("{:?}", values.iter().skip_while(|&&value| value < 2).next());
    println!("{:?}", values.iter().take_while(|value| **value < 0).next());
    let held = pairs.iter().take_while(|&&(_, holds)| holds).map(|(value, _)| value);
    println!("{}", held.sum::<i32>());
    let from = pairs.into_iter().skip_while(|(value, holds)| *holds && *value < 3);
    println!("{:?}", from.collect::<Vec<_>>());
    let mut ended = values.iter().take_while(|value| traced("ended", **value) != 2);
    for _ in 0..5 {
        println!("{:?}", ended.next());
    }
    let mut again = values.iter().map_while(|value| {
        let value = traced("again", *value);
        if value % 2 == 1 { Some(value * 10) } else { None }
    });
    for _ in 0..7 {
        println!("{:?}", again.next());
    }
}

pub fn inspected(values: &[i32]) {
    let mut seen = 0;
    let sum: i32 = values.iter().copied().inspect(show).inspect(|value| seen += value).sum();
    println!("{sum} {seen}");
    let mut last = 0;
    let shown = values.iter().inspect(|&value| last = *value).filter(|value| **value % 2 == 0);
    println!("{:?}", shown.collect::<Vec<_>>());
    println!("{last}");
    values.iter().inspect(|_| println!("nobody asks"));
}

pub fn left_after(values: &[i32], text: &str) {
    let mut it = values.iter().map(|value| traced("ask", *value));
    let first: Vec<i32> = it.by_ref().take(1).collect();
    let small: Vec<i32> = it.by_ref().take_while(|value| *value < 3).collect();
    println!("{first:?} {small:?}");
    for value in it.by_ref() {
        println!("one {value}");
        break;
    }
    let rest = it.by_ref();
    println!("{:?} {:?}", rest.next(), rest.by_ref().next());
    println!("{:?} {:?}", it.next(), it.next());
    let mut chars = text.chars();
    let word: String = "word".to_string();
    let count = chars.by_ref().skip_while(|c| *c == ' ').take_while(|c| *c != ' ').filter(|c| *c != 'b');
    println!("{word} {}", count.map(|_| 1).sum::<i32>());
    println!("{:?}", chars.collect::<Vec<char>>());
    let mut digits = text.chars().map_while(digit);
    println!("{:?}", digits.by_ref().collect::<Vec<u32>>());
    println!("{:?} {:?}", digits.next(), digits.next());
}

pub fn flattened(rows: Vec<Vec<i32>>, options: &[Option<i32>], text: &str) {
    println!("{:?}", rows.iter().flatten().collect::<Vec<_>>());
    println!("{}", options.iter().flatten().sum::<i32>());
    let mut found = rows.iter().map(|row| row.first()).flatten();
    println!("{:?} {:?} {:?} {:?}", found.next(), found.next(), found.next(), found.next());
    println!("{:?}", text.split(' ').flat_map(letters).collect::<Vec<_>>());
    println!("{:?}", text.split(' ').flat_map(|word| word.chars().skip(1)).collect::<Vec<_>>());
    let deep = vec![vec![Some(1), None], vec![], vec![Some(3)]];
    println!("{}", deep.iter().flatten().flatten().sum::<i32>());
    println!("{:?}", deep.into_iter().flatten().flatten().collect::<Vec<i32>>());
    let mut moved: Vec<i32> = rows.into_iter().flatten().collect();
    moved.push(0);
    println!("{moved:?}");
}

pub fn trees(trees: Vec<Tree>) {
    let names = trees.iter().flat_map(Tree::children).flat_map(|tree| &tree.children);
    println!("{:?}", names.map(|tree| &tree.name).collect::<Vec<_>>());
    let heaviest = trees.iter().flat_map(Tree::heaviest).flat_map(Tree::heaviest);
    println!("{:?}", heaviest.map(|tree| tree.name.clone()).collect::<Vec<_>>());
    println!("{:?}", trees.iter().flat_map(|tree| &tree.weight).collect::<Vec<_>>());
    println!("{} {}", trees[0].flatten(), trees[0].by_ref());
    let mut copies: Vec<Tree> = trees.iter().flat_map(|tree| tree.children.clone()).collect();
    copies[0].name.push_str(" copied");
    println!("{} {}", copies[0].name, trees[0].children[0].name);
    let own: Vec<Tree> = trees.into_iter().flat_map(|tree| tree.children).collect();
    println!("{}", own.len());
}

pub fn captured(rows: &[Vec<i32>], other: &[i32]) {
    let cells = rows.iter().enumerate().flat_map(|(y, row)| {
        row.iter().enumerate().map(move |(x, cell)| (y, x, *cell))
    });
    for (y, x, cell) in cells {
        println!("{y} {x} {cell}");
    }
    let mut asked = 0;
    let sums = rows.iter().flat_map(|row| {
        asked += 1;
        let before = asked;
        let given = row.iter().map(move |value| value * 100 + before);
        asked += 10;
        given
    });
    println!("{:?}", sums.collect::<Vec<_>>());
    println!("{asked}");
    let mut factor = 2;
    let products = rows.iter().flat_map(move |row| {
        row.iter().map(move |value| {
            factor += 1;
            value * factor
        })
    });
    factor = 50;
    println!("{:?} {factor}", products.collect::<Vec<_>>());
    let mut beside = &rows[0][..];
    let lengths = rows.iter().flat_map(|row| row.iter().map(|value| *value as usize + beside.len()));
    beside = other;
    println!("{:?} {}", lengths.collect::<Vec<_>>(), beside.len());
    let mut before = other;
    let shifted = rows.iter().flat_map(|row| {
        let given = before.iter().take(2);
        before = row;
        given
    });
    println!("{:?}", shifted.collect::<Vec<_>>());
}

pub fn given_in_turn(values: &[i32]) {
    let mut inner = 0;
    let mut turns = values.iter().flat_map(|value| {
        inner += traced("turn", *value);
        values.iter().skip_while(move |other| traced("before", **other) < *value)
    });
    println!("{:?} {:?}", turns.next(), turns.next());
    println!("{:?}", turns.by_ref().take(3).collect::<Vec<_>>());
    println!("{:?}", turns.collect::<Vec<_>>());
    println!("{inner}");
}

pub fn ended_twice(values: &[i32], text: &str) {
    let goes_on = values.iter().map_while(|value| {
        let value = traced("until", *value);
        if value == 2 { None } else { Some(value) }
    });
    let mut once = goes_on.flat_map(|value| vec![value, -value]);
    for _ in 0..6 {
        println!("{:?}", once.next());
    }
    let zipped = values.iter().map(|value| traced("left", *value)).zip(text.chars());
    let mut twice = zipped.flat_map(|(value, c)| if value > 1 { Some(c) } else { None });
    for _ in 0..4 {
        println!("{:?}", twice.next());
    }
    let mut on_both = values
        .iter()
        .filter_map(|value| Some(traced("left", *value)))
        .zip(values.iter().take_while(|value| traced("right", **value) < 3))
        .inspect(|(a, b)| println!("both {a} {b}"));
    for _ in 0..4 {
        println!("{:?}", on_both.next());
    }
}

pub fn asked_after_the_end(values: &[i32], text: &str) {
    let paired = values.iter().map(|value| traced("pair", *value)).zip(text.chars());
    let mut ended = paired.take_while(|(value, _)| *value < 2);
    for _ in 0..4 {
        println!("{:?}", ended.next());
    }
    let paired = values.iter().map(|value| traced("pair", *value)).zip(text.chars());
    let mut mapped = paired.map_while(|(value, c)| if value > 0 { Some(c) } else { None });
    for _ in 0..4 {
        println!("{:?}", mapped.next());
    }
    let mut inner = values.iter().take(2).flat_map(|value| {
        let paired = values.iter().map(|other| traced("inner", *other)).zip(text.chars());
        paired.map(move |(other, c)| (*value, other, c))
    });
    while let Some((value, other, c)) = inner.next() {
        println!("{value} {other} {c}");
    }
    println!("{:?}", inner.next());
    let ones = values.iter().map_while(|value| if *value < 9 { Some(*value) } else { None });
    let paired = ones.flat_map(|value| Some(value)).map(|value| traced("dropped", value));
    let mut dropped = paired.zip(text.chars()).flat_map(|(value, _)| Some(value));
    for _ in 0..4 {
        println!("{:?}", dropped.next());
    }
}

pub fn held_by_inner(rows: &[Vec<i32>], short: &[u8], long: &[u8]) {
    let mut beside = short;
    let add = |value: &i32| *value as usize + beside.len();
    let sums = rows.iter().flat_map(|row| row.iter().map(&add));
    beside = long;
    println!("{:?} {}", sums.collect::<Vec<_>>(), beside.len());
    let mut beside = short;
    let sums = rows.iter().flat_map(|row| {
        let given = row.iter().flat_map(|_| row.iter().map(|value| *value as usize + beside.len()));
        beside = long;
        given
    });
    println!("{:?}", sums.collect::<Vec<_>>());
    let mut count = 0;
    let mut counted = rows.iter().flat_map(|row| {
        count += 1;
        row
    });
    let asked = (counted.next(), counted.next(), counted.next(), counted.next(), count);
    println!("{asked:?}");
    let sums = rows.iter().map(|row| row.iter()).map(|row| row.sum::<i32>());
    println!("{:?}", sums.collect::<Vec<_>>());
}

pub fn divided(values: &[i32], divide: impl Fn(i32) -> i32) {
    let mut rest = values.iter().flat_map(|value| {
        let value = *value;
        values.iter().take(2).map(move |other| (value, *other))
    });
    let quotients = rest.by_ref().filter_map(|(a, b)| if a > b { Some(divide(a - b)) } else { None });
    println!("{}", quotients.sum::<i32>());
    println!("{:?}", rest.next());
}
