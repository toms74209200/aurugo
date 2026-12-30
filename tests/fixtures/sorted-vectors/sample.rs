use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: u8,
    names: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Dot,
    Line(u8),
    Circle { radius: f64 },
}

#[derive(Debug, Clone)]
struct Half {
    n: usize,
    at: usize,
}

impl PartialEq for Half {
    fn eq(&self, other: &Half) -> bool {
        println!("{} at {} == {} at {}", self.n, self.at, other.n, other.at);
        self.n / 2 == other.n / 2
    }
}

#[derive(Debug)]
struct Below {
    n: u8,
}

impl PartialEq for Below {
    fn eq(&self, other: &Below) -> bool {
        println!("{} below {}", self.n, other.n);
        self.n < other.n
    }
}

#[derive(Debug)]
struct Labeled<T> {
    label: u8,
    value: T,
}

impl<T: PartialEq> PartialEq for Labeled<T> {
    fn eq(&self, other: &Self) -> bool {
        println!("labels {} {}", self.label, other.label);
        self.value == other.value
    }
}

#[derive(Debug, Clone)]
struct Shelf {
    rows: Vec<Vec<u8>>,
    boxed: Box<Vec<u8>>,
    inner: Option<Box<Shelf>>,
    asked: usize,
}

#[derive(Debug, Clone)]
enum Stored {
    Many(Vec<char>, u8),
    Named { values: Vec<char> },
    Nothing,
}

struct Pile {
    values: Vec<u8>,
}

impl Pile {
    fn sort(&mut self) {
        println!("sort of a pile");
        self.values.sort();
    }

    fn dedup(&mut self) -> usize {
        self.values.dedup();
        self.values.len()
    }

    fn is_sorted(&self) -> u8 {
        7
    }
}

struct Stack {
    values: Vec<u8>,
}

trait Sorting {
    fn sort(&mut self);
}

impl Sorting for Stack {
    fn sort(&mut self) {
        println!("sort of a stack");
        self.values.reverse();
    }
}

impl Shelf {
    fn next(&mut self) -> usize {
        self.asked += 1;
        self.asked - 1
    }

    fn tidy(&mut self) {
        let row = self.next();
        self.rows[row].sort();
        self.rows[row].dedup();
        let row = self.next();
        self.rows[row][1..].sort();
        self.boxed.sort();
        self.boxed.dedup();
        if let Some(inner) = &mut self.inner {
            inner.tidy();
        }
    }

    fn row(&mut self, at: usize) -> &mut Vec<u8> {
        println!("row {at}");
        &mut self.rows[at]
    }
}

fn numbers(length: usize, kinds: usize) -> Vec<usize> {
    let mut last = length * 7 + kinds;
    let mut values = Vec::new();
    while values.len() < length {
        last = (last * 75 + 74) % 65_537;
        values.push(last / 7 % kinds);
    }
    values
}

fn ordered<T: Ord>(values: &mut Vec<T>) -> bool {
    let before = values.is_sorted();
    values.sort();
    before
}

fn ordered_part<T: Ord>(values: &mut [T]) {
    values.sort_unstable();
}

fn is_rising<T: PartialOrd>(values: &[T]) -> bool {
    values.is_sorted()
}

fn without_repeats<T: PartialEq>(mut values: Vec<T>) -> Vec<T> {
    values.dedup();
    values
}

fn text(n: usize) -> String {
    match n {
        0 => "b".to_string(),
        1 => String::new(),
        2 => "é".to_string(),
        3 => "ab".to_string(),
        _ => "B".to_string(),
    }
}

fn letter(n: usize) -> char {
    match n {
        0 => 'b',
        1 => '漢',
        2 => '😀',
        3 => 'é',
        _ => 'B',
    }
}

pub fn of_each_length() {
    for length in 0..71 {
        for kinds in 1..6 {
            let mut values = numbers(length, kinds);
            let started_sorted = values.is_sorted();
            values.dedup();
            println!("{started_sorted} {} {values:?}", values.len());
            values.sort();
            println!("{} {values:?}", values.is_sorted());
            values.dedup();
            println!("{values:?}");
            let mut texts: Vec<String> = numbers(length, kinds).into_iter().map(text).collect();
            texts.dedup();
            texts.sort_unstable();
            println!("{texts:?}");
        }
    }
}

pub fn of_each_element() {
    let mut small: Vec<u8> = vec![200, 3, 255, 0, 3];
    let mut signed: Vec<i8> = vec![100, -128, 127, 0, -1];
    let mut wide = vec![u64::MAX, 0, 1 << 63];
    let mut deep = vec![i64::MIN, i64::MAX, -1];
    let mut sizes = vec![4_000_000_000usize, 0, 7];
    let mut letters: Vec<char> = (0..5).map(letter).collect();
    let mut literals = vec!["ab", "", "é", "z", "a", "Z"];
    println!(
        "{} {} {}",
        ordered(&mut small),
        ordered(&mut signed),
        ordered(&mut wide)
    );
    deep.sort();
    sizes.sort_unstable();
    letters.sort();
    literals.sort();
    println!("{small:?} {signed:?} {wide:?} {deep:?} {sizes:?} {letters:?} {literals:?}");
    println!("{} {}", letters.is_sorted(), is_rising(&literals));
}

pub fn of_references() {
    let names: Vec<String> = numbers(30, 5).into_iter().map(text).collect();
    let mut lent: Vec<&String> = names.iter().collect();
    println!("{}", lent.is_sorted());
    lent.sort();
    println!("{} {lent:?} {names:?}", lent.is_sorted());
    let mut twice: Vec<_> = lent.iter().rev().collect();
    twice.dedup();
    twice.sort();
    println!("{twice:?}");
    let values = vec![6, 2, 6, 4];
    let mut lent: Vec<&i32> = values.iter().collect();
    ordered(&mut lent);
    lent.dedup();
    println!("{lent:?} {values:?}");
}

pub fn of_parts() {
    let mut values = numbers(40, 9);
    values[1..30].sort();
    println!("{values:?} {}", values[1..30].is_sorted());
    values[35..].sort_unstable();
    ordered_part(&mut values[..=4]);
    let rest = &mut values[20..33];
    rest.reverse();
    println!("{}", rest.is_sorted());
    rest.sort();
    println!("{} {values:?}", values[..0].is_sorted());
}

pub fn of_floats() {
    let values = vec![f64::NAN, 1.0, 2.0, 2.0, f64::NAN, -0.0];
    for end in 0..7 {
        for start in 0..end + 1 {
            println!("{start}..{end} {}", values[start..end].is_sorted());
            println!("{}", is_rising(&values[start..end]));
        }
    }
    let lent: Vec<&f64> = values.iter().collect();
    println!(
        "{} {}",
        lent.is_sorted(),
        vec![-0.0, 0.0f32, -0.0].is_sorted()
    );
    println!(
        "{}",
        vec![f64::NEG_INFINITY, 0.5, f64::INFINITY].is_sorted()
    );
    let mut values = vec![0.0, -0.0, 0.0, f32::NAN, f32::NAN, 1.0, 1.0];
    values.dedup();
    println!("{values:?}");
}

pub fn equal_by_derive() {
    let point = |x, name: &str| Point {
        x,
        names: vec![name.to_string()],
    };
    let mut points = vec![point(1, "a"), point(1, "a"), point(1, "b"), point(1, "a")];
    points.dedup();
    println!("{points:?}");
    let mut shapes = vec![
        Shape::Dot,
        Shape::Dot,
        Shape::Line(1),
        Shape::Line(1),
        Shape::Line(2),
        Shape::Circle { radius: 0.0 },
        Shape::Circle { radius: -0.0 },
        Shape::Circle { radius: f64::NAN },
        Shape::Circle { radius: f64::NAN },
    ];
    shapes.dedup();
    println!("{shapes:?}");
    println!("{:?}", without_repeats(vec![(), (), ()]));
    println!(
        "{:?}",
        without_repeats(vec![Some(1), None, None, Some(1), Some(1)])
    );
    println!(
        "{:?}",
        without_repeats(vec![vec![1], vec![1], vec![], vec![], vec![1]])
    );
    println!(
        "{:?}",
        without_repeats(vec![Box::new('a'), Box::new('a'), Box::new('b')])
    );
    println!(
        "{:?}",
        without_repeats(vec![(1, true), (1, true), (1, false)])
    );
    println!(
        "{:?}",
        without_repeats(vec![Ok(1), Ok(1), Err("a"), Err("a")])
    );
    println!("{:?}", without_repeats(vec![true, true, false, true]));
}

pub fn equal_by_hand() {
    let halves = |length| {
        let halves = numbers(length, 6).into_iter().enumerate();
        halves.map(|(at, n)| Half { n, at }).collect::<Vec<_>>()
    };
    for length in vec![0, 1, 2, 3, 12, 40] {
        let mut values = halves(length);
        values.dedup();
        println!("{values:?}");
    }
    let mut below: Vec<Below> = vec![5, 3, 4, 6, 2, 1, 7]
        .into_iter()
        .map(|n| Below { n })
        .collect();
    below.dedup();
    println!("{below:?}");
    let owned = halves(9);
    let mut lent: Vec<&Half> = owned.iter().collect();
    lent.dedup();
    println!("{lent:?}");
    let mut inside: Vec<Option<Half>> = halves(9).into_iter().map(Some).collect();
    inside.dedup();
    println!("{inside:?}");
    println!("{:?}", without_repeats(halves(8)));
    println!("{:?}", without_repeats(vec![halves(2), halves(2)]));
    let labeled = vec![
        Labeled {
            label: 1,
            value: Half { n: 0, at: 0 },
        },
        Labeled {
            label: 2,
            value: Half { n: 1, at: 1 },
        },
        Labeled {
            label: 3,
            value: Half { n: 2, at: 2 },
        },
    ];
    println!("{:?}", without_repeats(labeled));
}

pub fn in_fields() {
    let inner = Shelf {
        rows: vec![vec![4, 4, 3], vec![9, 8, 7]],
        boxed: Box::new(vec![6, 5, 5]),
        inner: None,
        asked: 0,
    };
    let mut shelf = Shelf {
        rows: vec![vec![2, 1, 1, 2], vec![3, 2, 1], vec![1, 0]],
        boxed: Box::new(vec![2, 1, 2]),
        inner: Some(Box::new(inner)),
        asked: 0,
    };
    let before = shelf.clone();
    shelf.tidy();
    shelf.row(2).sort();
    shelf.row(1).dedup();
    let at = shelf.rows.len() - 1;
    shelf.rows[at].push(9);
    println!("{shelf:?} {before:?}");
}

pub fn in_enums() {
    let mut stored = vec![
        Stored::Many(vec!['c', 'a', 'a', 'b'], 1),
        Stored::Named {
            values: vec!['b', 'b', 'a'],
        },
        Stored::Nothing,
    ];
    let before = stored.clone();
    for one in &mut stored {
        match one {
            Stored::Many(values, count) => {
                values.sort();
                values.dedup();
                *count += 1;
            }
            Stored::Named { values } => values.dedup(),
            Stored::Nothing => {}
        }
        if let Stored::Named { values } = one {
            values.sort();
        }
    }
    println!("{stored:?} {before:?}");
    let mut some = Some(vec![2, 1, 1]);
    if let Some(values) = &mut some {
        values.dedup();
        values.sort();
    }
    println!("{some:?}");
}

pub fn in_maps() {
    let mut by_name = HashMap::new();
    by_name.insert("a", vec![3, 1, 3, 3]);
    by_name.insert("b", vec![2, 2, 1]);
    let before = by_name.clone();
    by_name.get_mut("a").unwrap().sort();
    by_name.get_mut("a").unwrap().dedup();
    by_name.entry("b").or_default().dedup();
    by_name.entry("c").or_default().sort();
    if let Some(values) = by_name.get_mut("b") {
        values.push(0);
        values.sort();
    }
    println!("{:?} {:?} {:?}", by_name["a"], by_name["b"], by_name["c"]);
    for values in by_name.values_mut() {
        values.reverse();
        values.push(9);
        values.push(9);
        values.dedup();
    }
    println!("{:?} {:?} {:?}", by_name["a"], by_name["b"], before["b"]);
    let mut names: Vec<_> = by_name.keys().cloned().collect();
    names.sort_unstable();
    println!("{names:?}");
}

pub fn in_rows() {
    let mut grid = vec![numbers(25, 4), numbers(3, 2), Vec::new()];
    let before = grid.clone();
    for row in &mut grid {
        row.sort();
    }
    println!("{grid:?}");
    for row in grid.iter_mut() {
        row.dedup();
    }
    grid.iter_mut().for_each(|row| row.push(1));
    grid.iter_mut().for_each(|row| row.sort_unstable());
    println!("{grid:?} {before:?}");
    grid.dedup();
    println!("{}", grid.len());
}

pub fn beside_clones() {
    let mut values = numbers(30, 5);
    let clone = values.clone();
    let part = values[3..9].to_vec();
    let rows = vec![values.clone(); 2];
    values.sort();
    println!("{values:?} {clone:?} {part:?} {rows:?}");
    let mut again = clone.clone();
    again.dedup();
    again.push(7);
    println!("{again:?} {clone:?}");
    let moved = again;
    let mut taken = moved;
    taken.sort();
    println!("{taken:?}");
}

pub fn in_closures() {
    let mut values = vec![3, 1, 1, 2];
    let mut once = || {
        values.dedup();
        values.sort();
        values.push(0);
    };
    once();
    once();
    println!("{values:?}");
    let sorted = |values: &mut Vec<i32>| values.sort();
    sorted(&mut values);
    println!("{values:?}");
}

pub fn known_later() {
    let mut values = Vec::new();
    values.sort();
    values.dedup();
    println!("{}", values.is_sorted());
    values.push(2u8);
    values.push(1);
    println!("{}", values.is_sorted());
    values.sort();
    println!("{values:?}");
}

pub fn in_order() {
    let shown = |before: bool, count: usize, after: bool| println!("{before} {count} {after}");
    let mut values = vec![3, 1, 2, 2];
    shown(
        values.is_sorted(),
        {
            values.sort();
            values.dedup();
            values.len()
        },
        values.is_sorted(),
    );
    while values.is_sorted() && !values.is_empty() {
        values.push(0);
    }
    println!("{values:?}");
}

fn slices(values: &mut Vec<u8>) {
    values.sort();
}

fn cmp(values: &mut Vec<u8>) {
    values.dedup();
}

pub fn beside_equal_names() {
    let mut pile = Pile {
        values: vec![2, 1, 1],
    };
    pile.sort();
    println!("{} {} {:?}", pile.dedup(), pile.is_sorted(), pile.values);
    let mut stack = Stack {
        values: vec![2, 1, 3],
    };
    stack.sort();
    println!("{:?}", stack.values);
    slices(&mut stack.values);
    cmp(&mut stack.values);
    let mut slices = stack.values;
    let cmp = slices.is_sorted();
    slices.reverse();
    slices.sort();
    println!("{slices:?} {cmp}");
}
