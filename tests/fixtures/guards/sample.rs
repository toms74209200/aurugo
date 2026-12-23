#[derive(Clone, PartialEq)]
pub enum Shape {
    Dot,
    Square(u32),
    Rect { w: u32, h: u32 },
    Label(String, Vec<u8>),
    Group(&'static Shape, &'static Shape),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Unit {
    Second,
    Minute,
    Hour,
}

struct Counter {
    calls: u32,
}

impl Counter {
    fn more_than(&mut self, limit: u32) -> bool {
        self.calls += 1;
        self.calls > limit
    }
}

fn told(name: &str, answer: bool) -> bool {
    println!("asked {name}");
    answer
}

fn sign(n: i32) -> i32 {
    match n {
        n if n < 0 => -1,
        0 => 0,
        _ if n > 100 => 2,
        _ => 1,
    }
}

fn in_order(n: u8) -> u8 {
    match n {
        1 if told("one", false) => 1,
        1 | 2 if told("one or two", n == 2) => 2,
        1 => 3,
        n if told("any", n > 5) && told("large", n > 7) => n,
        2 | 6 => 4,
        _ => 5,
    }
}

fn area(shape: &Shape, limit: u32) -> u32 {
    match shape {
        Shape::Square(side) if *side > limit => limit * limit,
        Shape::Square(side) => side * side,
        Shape::Rect { w, h } if w == h || *w > limit => *w,
        Shape::Rect { w: side, .. } | Shape::Square(side) if *side == 3 => 33,
        Shape::Rect { h, .. } => *h,
        Shape::Label(text, bytes) if text.len() == bytes.len() => 7,
        Shape::Label(text, _) if text == "none" => 8,
        Shape::Group(Shape::Square(a), Shape::Square(b)) if a > b => a - b,
        Shape::Group(Shape::Dot, other) if **other == Shape::Dot => 9,
        Shape::Dot | Shape::Label(..) | Shape::Group(..) => 0,
    }
}

fn with_statements(shape: Shape, step: u32) -> u32 {
    let mut count = 0;
    let found = match shape {
        Shape::Dot => 1,
        Shape::Square(side)
            if {
                count += 1;
                let next = side + step;
                next > 3
            } =>
        {
            side
        }
        Shape::Square(_) => 2,
        _ if match step {
            1 => true,
            _ => false,
        } =>
        {
            3
        }
        Shape::Rect { w, .. } if w > 3 => w,
        Shape::Rect { w, .. }
            if {
                count += 10;
                w == 2
            } =>
        {
            count
        }
        Shape::Label(text, bytes)
            if {
                count += 100;
                text.is_empty()
            } =>
        {
            if text.len() < bytes.len() { 70 } else { 71 }
        }
        _ => 4,
    };
    found + count
}

fn all_with_statements(step: u32) -> u32 {
    let mut counter = Counter { calls: 0 };
    match step {
        1 if counter.more_than(0) => counter.calls,
        n if counter.more_than(1) => n + counter.calls,
        2 if counter.more_than(1) => 20,
        n => n * 100 + counter.calls,
    }
}

fn of_option(value: Option<u32>) -> u32 {
    match value {
        Some(n) if n > 5 => n,
        _ => 0,
    }
}

fn of_text(value: Option<String>) -> String {
    match value {
        Some(text) if text.is_empty() => "empty".to_string(),
        Some(text) => text,
        None if told("none", true) => "nothing".to_string(),
        None => "never".to_string(),
    }
}

fn of_result(value: Result<u32, u32>) -> u32 {
    match value {
        Ok(n) | Err(n) if n > 5 => n,
        Ok(n) => n + 100,
        Err(1 | 2) if told("small error", true) => 1,
        Err(_) => 0,
    }
}

fn of_unit(unit: Unit, is_long: bool) -> u32 {
    match unit {
        Unit::Second if is_long => 0,
        Unit::Minute | Unit::Hour if is_long => 60,
        Unit::Second => 1,
        Unit::Minute => 2,
        Unit::Hour => 3,
    }
}

fn of_words(text: &str, has_more: bool) -> u8 {
    match text {
        "a" | "b" if has_more => 1,
        "a" => 2,
        text if text.len() > 3 => 3,
        _ => 4,
    }
}

fn of_bool(value: bool, other: bool) -> u8 {
    match value {
        true if other => 1,
        true => 2,
        false if other => 3,
        false => 4,
        _ if other => 5,
    }
}

fn together(n: u8, is_fine: bool) -> u8 {
    match n {
        1 | _ if is_fine => 1,
        1 => 2,
        _ => 3,
    }
}

fn with_old_value(mut a: i32) -> i32 {
    match { a } {
        n if {
            a += 1;
            n > 5
        } =>
        {
            a
        }
        n => n * 10 + a,
    }
}

fn shadowed(n: u8, limit: u8) -> u8 {
    let limit = match n {
        limit if limit > 9 => limit,
        n if n == limit => {
            let n = n + 1;
            n
        }
        n => match n {
            n if n > 1 => n,
            limit => limit + 50,
        },
    };
    limit
}

fn in_loop(list: Vec<u32>) -> u32 {
    let mut sum = 0;
    'all: for item in list {
        match item {
            0 => continue,
            n if n > 50 => break 'all,
            n if {
                sum += 1;
                n > 9
            } =>
            {
                break;
            }
            n => sum += n,
        }
    }
    sum
}

fn first_even(list: &[u32]) -> Option<u32> {
    for item in list {
        match item {
            n if n % 2 == 0 => return Some(*n),
            _ => {}
        }
    }
    None
}

pub fn integers() {
    for n in vec![-5, 0, 7, 101] {
        println!("{}", sign(n));
    }
    for n in 0..10 {
        println!("{}", in_order(n));
    }
    println!("{} {}", with_old_value(5), with_old_value(6));
    println!("{} {} {}", together(1, true), together(1, false), together(2, false));
    println!("{} {} {} {}", shadowed(10, 1), shadowed(3, 3), shadowed(5, 3), shadowed(1, 3));
}

pub fn shapes() {
    let shapes = vec![
        Shape::Dot,
        Shape::Square(2),
        Shape::Square(9),
        Shape::Rect { w: 2, h: 2 },
        Shape::Rect { w: 9, h: 4 },
        Shape::Rect { w: 3, h: 4 },
        Shape::Rect { w: 2, h: 5 },
        Shape::Label("ab".to_string(), vec![1, 2]),
        Shape::Label("none".to_string(), vec![]),
        Shape::Label(String::new(), vec![1]),
        Shape::Group(&Shape::Square(5), &Shape::Square(3)),
        Shape::Group(&Shape::Square(3), &Shape::Square(5)),
        Shape::Group(&Shape::Dot, &Shape::Dot),
        Shape::Group(&Shape::Dot, &Shape::Square(1)),
    ];
    for shape in shapes {
        println!("{}", area(&shape, 5));
        println!("{} {}", with_statements(shape.clone(), 0), with_statements(shape, 1));
    }
}

pub fn statements() {
    for step in 0..4 {
        println!("{}", all_with_statements(step));
    }
    println!("{}", in_loop(vec![1, 0, 2, 10, 3]));
    println!("{}", in_loop(vec![1, 51, 2]));
    println!("{}", first_even(&vec![1, 3, 4, 6]) == Some(4));
    println!("{}", first_even(&vec![1]) == None);
}

pub fn of_library() {
    println!("{} {} {}", of_option(Some(6)), of_option(Some(5)), of_option(None));
    for text in vec![Some(String::new()), Some("text".to_string()), None] {
        println!("{}", of_text(text));
    }
    for value in vec![Ok(6), Ok(1), Err(7), Err(2), Err(3)] {
        println!("{}", of_result(value));
    }
}

fn unread(list: &Vec<u8>, is_true: bool) -> u8 {
    let last = list.len();
    let first = match last {
        _ if is_true => 1,
        _ => 2,
    };
    match list.len() {
        _ if is_true => first,
        _ if list.is_empty() => 10 + first,
        _ => 20 + first,
    }
}

pub fn constants() {
    for is_true in vec![true, false] {
        for unit in vec![Unit::Second, Unit::Minute, Unit::Hour] {
            println!("{}", of_unit(unit, is_true));
        }
        for text in vec!["a", "b", "long", "c"] {
            println!("{}", of_words(text, is_true));
        }
        println!("{} {}", of_bool(true, is_true), of_bool(false, is_true));
        println!("{} {}", unread(&vec![], is_true), unread(&vec![1], is_true));
    }
}

pub struct Sides {
    pub left: Option<u8>,
    pub right: Option<u8>,
}

pub enum Nested {
    One(u8),
    Two(Sides),
}

fn of_nested(value: &Nested) -> u8 {
    match value {
        Nested::One(n)
        | Nested::Two(
            Sides { left: Some(n), right: None } | Sides { left: None, right: Some(n) },
        ) if *n > 5 => *n,
        Nested::One(n @ (0 | 1..)) | Nested::Two(Sides { left: Some(n @ (0..=3 | 2..)), .. })
            if *n > 2 =>
        {
            10 + *n
        }
        Nested::One(n)
        | Nested::Two(Sides { left: Some(n), .. } | Sides { right: Some(n), .. }) => 20 + *n,
        _ => 0,
    }
}

pub fn nested_alternatives() {
    for n in 0..8 {
        println!("{}", of_nested(&Nested::One(n)));
        for side in vec![None, Some(1), Some(4), Some(7)] {
            let sides = Sides { left: Some(n), right: side };
            println!("{}", of_nested(&Nested::Two(sides)));
            let sides = Sides { left: None, right: side };
            println!("{}", of_nested(&Nested::Two(sides)));
        }
    }
}
