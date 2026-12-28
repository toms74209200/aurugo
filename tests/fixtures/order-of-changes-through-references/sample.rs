use std::ops::AddAssign;

struct Log {
    seen: i32,
    values: Vec<i32>,
    text: String,
}

fn empty() -> Log {
    Log {
        seen: 0,
        values: vec![1, 2, 3],
        text: String::new(),
    }
}

fn next(a: &mut i32) -> i32 {
    *a += 1;
    *a
}

fn joined(a: i32, b: i32, c: i32) -> i32 {
    a * 10000 + b * 100 + c
}

pub fn arguments() {
    let mut a = 1;
    println!("{}", joined(a, next(&mut a), a));
    println!("{}", joined(next(&mut a), a, next(&mut a)));
    let behind = &mut a;
    println!("{}", joined(*behind, next(behind), *behind));
    let tuple = (*behind, next(&mut *behind), *behind);
    println!("{} {} {}", tuple.0, tuple.1, tuple.2);
    let list = vec![a, next(&mut a), a];
    println!("{} {} {}", list[0], list[1], list[2]);
    println!("{}", a + next(&mut a) * 2 - a);
    println!("{} {a}", next(&mut a) > 9 && next(&mut a) > 100);
    let inside = joined(
        a,
        {
            let behind = &mut a;
            *behind = 5;
            *behind
        },
        a,
    );
    println!("{inside}");
}

pub fn options() {
    let mut a = Some(1);
    let changed = joined(
        a.unwrap(),
        if let Some(b) = &mut a {
            *b += 1;
            *b
        } else {
            0
        },
        a.unwrap(),
    );
    println!("{changed}");
}

fn seen(log: &mut Log, step: i32) -> i32 {
    log.seen = log.seen * 10 + step;
    step
}

fn index(log: &mut Log, step: i32) -> usize {
    seen(log, step);
    1
}

fn first(log: &mut Log, step: i32) -> &mut i32 {
    seen(log, step);
    &mut log.values[0]
}

fn text(log: &mut Log, step: i32) -> &mut String {
    seen(log, step);
    &mut log.text
}

fn shown(log: &mut Log, step: i32) -> String {
    seen(log, step);
    format!("[{}]", log.seen)
}

pub fn assignments() {
    let mut a = empty();
    let mut b = empty();
    *first(&mut a, 1) = seen(&mut a, 2);
    println!("{} {}", a.seen, a.values[0]);
    *first(&mut a, 3) += seen(&mut a, 4);
    println!("{} {}", a.seen, a.values[0]);
    *text(&mut a, 5) += &shown(&mut b, 6);
    println!("{} {}", a.seen, a.text);
    b.values[index(&mut a, 7)] = seen(&mut a, 8);
    println!("{} {}", a.seen, b.values[1]);
    b.values[index(&mut a, 1)] += seen(&mut a, 2);
    println!("{} {}", a.seen, b.values[1]);
}

fn same<T>(log: &mut Log, step: i32, value: T) -> T {
    seen(log, step);
    value
}

fn start<'a, T>(values: &'a mut Vec<T>, log: &mut Log) -> &'a mut T {
    seen(log, 3);
    &mut values[0]
}

fn increased<T: AddAssign>(values: &mut Vec<T>, by: (T, T), log: &mut Log) {
    values[index(log, 1)] += same(log, 2, by.0);
    *start(values, log) += same(log, 4, by.1);
}

pub fn generic_assignments() {
    let mut a = empty();
    let mut numbers = vec![1, 2];
    increased(&mut numbers, (10, 20), &mut a);
    println!("{} {numbers:?}", a.seen);
    let mut bytes = vec![3u8, 4];
    increased(&mut bytes, (50, 60), &mut a);
    println!("{} {bytes:?}", a.seen);
}

fn increased_by_a_value_known_later<T: AddAssign>(values: &mut Vec<T>, by: T, log: &mut Log) {
    let mut later = vec![];
    *start(values, log) += same(log, 4, later.pop()).unwrap_or(by);
    if log.seen == 0 {
        later.push(values.remove(0));
    }
}

pub fn assignments_of_types_known_later() {
    let mut a = empty();
    let mut numbers = Vec::new();
    let mut references = Vec::new();
    let mut texts = Vec::new();
    let mut b = empty();
    for step in 1..3 {
        if step == 2 {
            *first(&mut a, 1) += same(&mut b, 2, numbers[0]);
            *first(&mut a, 3) += same(&mut b, 4, references[0]);
            *text(&mut a, 5) += same(&mut b, 6, texts[0]);
        }
        numbers.push(step * 10);
        references.push(&7);
        texts.push("t");
    }
    println!("{} {} {} {}", a.seen, b.seen, a.values[0], a.text);
    let mut add = |x, mut y, z| {
        *first(&mut a, 1) += {
            y = z;
            x
        };
        *first(&mut a, 2) += y;
    };
    add(3, &4, &5);
    println!("{} {}", a.seen, a.values[0]);
    let mut number = |mut x, y| {
        *first(&mut a, {
            x = y;
            3
        }) += x
    };
    number(10, 20);
    let mut reference = |mut x, y| {
        *first(&mut a, {
            x = y;
            4
        }) += x
    };
    reference(&100, &200);
    println!("{} {}", a.seen, a.values[0]);
    let mut bytes = vec![1u8, 2];
    increased_by_a_value_known_later(&mut bytes, 5, &mut a);
    println!("{} {bytes:?}", a.seen);
    let mut replaced = &mut a;
    let mut later = Vec::new();
    for step in 1..3 {
        if step == 2 {
            replaced.seen += {
                replaced = &mut b;
                later[0]
            };
        }
        later.push(step);
    }
    println!("{}", replaced.seen);
    println!("{}", a.seen);
}

pub fn results() {
    let mut a = empty();
    let all = joined(*first(&mut a, 1), next(first(&mut a, 2)), *first(&mut a, 3));
    println!("{all} {}", a.seen);
    println!("{}", *first(&mut a, 4) + next(first(&mut a, 5)) * 10);
    println!("{} {}", a.seen, a.values[0]);
}

pub fn borrows() {
    let mut a = empty();
    let mut list = vec![1, 2, 3];
    let place = &mut list[index(&mut a, 1) + 1];
    *place += seen(&mut a, 2);
    println!("{} {}", a.seen, list[2]);
    let mut i = 0;
    let place = &mut list[i];
    i = 2;
    *place = 9;
    println!("{} {} {i}", list[0], list[2]);
}

pub fn conditions() {
    let mut a = 0;
    while next(&mut a) < 6 {
        if a % 2 == 0 {
            continue;
        }
        println!("{a}");
    }
    let mut b = 0;
    let chosen = if next(&mut a) > 3 && next(&mut b) > 1 {
        a
    } else {
        b
    };
    println!("{chosen} {a} {b}");
}

struct Cursor<'a> {
    text: &'a str,
    bytes: &'a [u8],
    values: &'a Vec<i32>,
}

impl Cursor<'_> {
    fn advance(&mut self) -> usize {
        self.text = &self.text[1..];
        self.bytes = &self.bytes[1..];
        0
    }

    fn part(&mut self) -> std::ops::Range<usize> {
        let start = self.advance();
        start..start + 2
    }
}

#[derive(Clone, Copy)]
struct Window<'a> {
    seen: &'a [i32],
}

struct Frame<'a> {
    window: Box<Window<'a>>,
    rest: Box<&'a [i32]>,
    pair: (Box<Window<'a>>, i32),
}

impl Frame<'_> {
    fn advance(&mut self) -> usize {
        self.window.seen = &self.window.seen[1..];
        *self.rest = &self.rest[1..];
        self.pair.0.seen = &self.pair.0.seen[1..];
        0
    }

    fn sum(&mut self) -> i32 {
        self.window.seen[self.advance()] * 100 + self.rest[self.advance()]
    }
}

pub fn boxed_receivers(values: &[i32], others: &[i32]) {
    let window = Window { seen: values };
    let mut frame = Frame {
        window: Box::new(window),
        rest: Box::new(values),
        pair: (Box::new(window), 1),
    };
    println!("{}", frame.window.seen[frame.advance()]);
    println!("{}", frame.rest[frame.advance()]);
    println!("{}", frame.pair.0.seen[frame.advance()]);
    println!("{}", frame.sum());
    println!("{}", { *frame.window }.seen[frame.advance()]);
    println!("{:?}", &frame.window.seen[frame.advance()..]);
    println!("{:?}", frame.rest.get(frame.advance()..));
    println!("{:?}", frame.rest.get(frame.advance()));
    let read = frame.window.seen[{
        frame.window = Box::new(Window { seen: others });
        0
    }];
    println!("{read}");
    let mut boxed = Box::new(values);
    let read = boxed[{
        *boxed = others;
        1
    }];
    println!("{read}");
    let mut kept = Some(frame);
    if let Some(inside) = &mut kept {
        let read = inside.window.seen[{
            inside.window.seen = values;
            2
        }];
        println!("{read}");
    }
}

pub fn receivers(text: &str, values: &Vec<i32>, others: &Vec<i32>) {
    let mut cursor = Cursor {
        text,
        bytes: text.as_bytes(),
        values,
    };
    println!("{}", cursor.bytes[cursor.advance()]);
    println!("{:?}", cursor.bytes.get(cursor.advance()));
    println!("{}", (&*cursor.bytes)[cursor.advance()]);
    println!("{}", (&cursor.bytes[..])[cursor.advance()]);
    println!("{}", &cursor.text[cursor.part()]);
    println!("{:?}", &cursor.bytes[cursor.part()]);
    println!("{:?}", &cursor.bytes[cursor.advance()..]);
    let read = cursor.values[{
        cursor.values = others;
        1
    }];
    println!("{read} {}", cursor.values[1]);
    let mut slice = &values[..];
    let read = slice[{
        slice = others;
        1
    }];
    println!("{read}");
    let mut slice = &values[..];
    let read = &slice[{
        slice = others;
        0..2
    }];
    println!("{read:?} {}", slice[0]);
    let mut slice = &values[..];
    let mut replace = || {
        slice = others;
        1
    };
    println!("{}", slice[replace()]);
}
