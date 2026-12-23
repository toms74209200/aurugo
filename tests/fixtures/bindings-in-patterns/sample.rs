#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Dot,
    Square(u32),
    Rect { w: u32, h: u32 },
    Label(String, Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Second,
    Minute,
    Hour,
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Line {
    pub from: Point,
    pub name: Option<String>,
}

fn named_number(n: u8) -> u8 {
    match n {
        small @ 1..=5 => small * 2,
        n @ (10 | 20 | 30..=39) => n + 1,
        n @ 50 | n @ 60.. if n % 2 == 0 => n / 2,
        all @ _ => all,
    }
}

fn named_unit(unit: Unit) -> Unit {
    match unit {
        long @ (Unit::Minute | Unit::Hour) => long,
        Unit::Second => Unit::Minute,
    }
}

fn named_option(value: Option<u8>) -> Option<u8> {
    match value {
        all @ Some(1..) => all,
        _ => Some(100),
    }
}

fn named_shape(shape: Shape) -> Shape {
    match shape {
        found @ Shape::Label(..) => found,
        found @ (Shape::Square(1) | Shape::Rect { .. }) => found,
        Shape::Square(side) => Shape::Rect { w: side, h: side },
        dot => dot,
    }
}

fn named_with_parts(line: &Line) -> i32 {
    match line {
        Line { from: start @ Point { x: 0, y }, .. } => start.x - y,
        whole @ Line { name: None, from: from @ Point { x, .. } } => whole.from.y + from.x + x,
        Line { name: text @ Some(name), .. } if *text == Some("c".to_string()) => {
            if name.is_empty() { 1 } else { 2 }
        }
        Line { from: Point { x: first @ (1 | 2), y: second @ ..5 }, .. } => first * 10 + second,
        Line { .. } => -1,
    }
}

fn changed(value: Option<u32>) -> u32 {
    match value {
        Some(mut n) => {
            n += 1;
            n *= 2;
            n
        }
        None => 0,
    }
}

fn changed_list(shape: Shape) -> usize {
    match shape {
        Shape::Label(mut text, mut bytes) => {
            text.push_str("!");
            bytes.push(4);
            text.len() * 10 + bytes.len()
        }
        Shape::Square(mut side) => {
            side = 1;
            7
        }
        mut other if other == Shape::Dot => {
            other = Shape::Square(3);
            if other == Shape::Square(3) { 1 } else { 2 }
        }
        _ => 0,
    }
}

fn changed_after_guard(n: u8) -> u8 {
    match n {
        mut n @ 1..=9 if n > 3 => {
            n -= 3;
            n
        }
        mut n => {
            n = n / 2;
            n
        }
    }
}

fn changed_in_either(value: Result<u8, u8>) -> u8 {
    match value {
        Ok(mut n) | Err(mut n) if n > 5 => {
            n += 1;
            n
        }
        Ok(mut n) | Err(mut n) => {
            n = 9;
            1
        }
    }
}

fn borrowed(shape: Shape) -> usize {
    let first = match shape {
        Shape::Label(ref text, ref bytes) => text.len() + bytes.len(),
        ref other @ Shape::Square(_) => {
            if *other == Shape::Square(2) { 20 } else { 30 }
        }
        ref other => {
            if *other == Shape::Dot { 40 } else { 50 }
        }
    };
    let second = match shape {
        Shape::Label(text, _) => text.len(),
        _ => 0,
    };
    first * 100 + second
}

fn behind(n: &u8) -> u8 {
    match n {
        &0 => 100,
        &(1 | 2) => 101,
        &n if n > 100 => n - 100,
        &(n @ 50..=60) => n - 50,
        &n => n,
    }
}

fn behind_twice(value: &Option<&u8>) -> u8 {
    match value {
        Some(found) => match found {
            &&3 => 1,
            &&n => n,
        },
        None => 0,
    }
}

fn behind_option(value: Option<&u8>) -> u8 {
    match value {
        Some(&1) => 11,
        Some(&n) => n,
        None => 0,
    }
}

fn behind_text(text: &str) -> usize {
    match text {
        &_ if text == "a" => 1,
        &ref text => text.len() + 10,
    }
}

fn behind_shape(shape: &Shape) -> u32 {
    match shape {
        &Shape::Square(side) => side,
        &Shape::Rect { w, h: ref height } => w + *height,
        &Shape::Label(ref text, _) => {
            if text.is_empty() { 1 } else { 2 }
        }
        &Shape::Dot => 3,
    }
}

fn grouped(n: i32) -> i32 {
    match n {
        (0) => 1,
        (-5..=-1) => 2,
        ((1 | 2) | (3 | 4)) => 3,
        (n) => n,
    }
}

fn behind_point(p: &Point) -> i32 {
    match p {
        &Point { x: 1, y } => y,
        &Point { x, .. } => x,
    }
}

fn next() -> u8 {
    println!("next");
    3
}

fn made_once() -> u8 {
    match next() {
        first @ second => first + second,
    }
}

fn largest(list: &[u8]) -> u8 {
    let mut best = None;
    for item in list {
        best = match best {
            Some(&found) if found >= *item => best,
            _ => Some(item),
        };
    }
    match best {
        Some(&best) => best,
        None => 0,
    }
}

pub fn named() {
    for n in vec![0, 1, 5, 9, 10, 35, 50, 60, 61] {
        println!("{}", named_number(n));
    }
    for unit in vec![Unit::Second, Unit::Minute, Unit::Hour] {
        println!("{}", named_unit(unit) == Unit::Minute);
    }
    println!("{}", named_option(Some(3)) == Some(3));
    println!("{}", named_option(Some(0)) == Some(100));
    println!("{}", named_shape(Shape::Square(1)) == Shape::Square(1));
    println!("{}", named_shape(Shape::Square(2)) == Shape::Rect { w: 2, h: 2 });
    println!("{}", named_shape(Shape::Dot) == Shape::Dot);
    let label = Shape::Label("a".to_string(), vec![1]);
    println!("{}", named_shape(label.clone()) == label);
    println!("{}", made_once());
}

pub fn parts() {
    let names = vec![None, Some("a".to_string()), Some("c".to_string()), Some("d".to_string())];
    for name in names {
        for x in 0..3 {
            let line = Line { from: Point { x, y: 4 }, name: name.clone() };
            println!("{} {}", named_with_parts(&line), behind_point(&line.from));
        }
    }
}

pub fn changes() {
    println!("{} {}", changed(Some(4)), changed(None));
    println!("{}", changed_list(Shape::Label("ab".to_string(), vec![1, 2, 3])));
    println!("{} {}", changed_list(Shape::Square(2)), changed_list(Shape::Dot));
    println!("{}", changed_list(Shape::Rect { w: 1, h: 1 }));
    for n in vec![1, 4, 9, 20] {
        println!("{}", changed_after_guard(n));
    }
    println!("{} {}", changed_in_either(Ok(6)), changed_in_either(Err(9)));
    println!("{} {}", changed_in_either(Ok(1)), changed_in_either(Err(2)));
}

pub fn references() {
    let shapes = vec![
        Shape::Dot,
        Shape::Square(2),
        Shape::Square(3),
        Shape::Rect { w: 1, h: 2 },
        Shape::Label("abc".to_string(), vec![1]),
    ];
    for shape in &shapes {
        println!("{} {}", behind_shape(shape), borrowed(shape.clone()));
    }
    for n in &vec![0, 2, 3, 50, 101] {
        println!("{} {} {}", behind(n), behind_twice(&Some(n)), behind_option(Some(n)));
    }
    println!("{} {}", behind_option(Some(&1)), behind_option(None));
    println!("{} {}", behind_text("a"), behind_text("abc"));
    println!("{} {}", largest(&vec![1, 7, 3]), largest(&vec![]));
}

pub fn groups() {
    for n in vec![0, -5, -1, -6, 1, 4, 5] {
        println!("{}", grouped(n));
    }
}
