pub enum Shape {
    Point,
    Line(u8),
    Square(u8, u8),
}

pub fn made(kind: u8) -> Shape {
    match kind {
        0 => Shape::Point,
        1 => Shape::Line(kind),
        2 => Shape::Square(kind, 3),
        other => panic!("no shape for {other}"),
    }
}

pub fn size(shape: &Shape) -> u8 {
    match shape {
        Shape::Point => panic!(),
        Shape::Line(length) => *length,
        Shape::Square(width, height) => {
            if width != height { panic!("{width} is not {height}, 100%") }
            width * height
        }
    }
}

pub fn alone(text: &str, form: u8) -> String {
    match form {
        0 => panic!("{text}"),
        1 => panic!("{}", text.to_string() + "!"),
        2 => panic!("{}", text.len()),
        3 => panic!("5% {{}}"),
        4 => panic!["{:>5}", text],
        5 => { panic!("statement"); }
        _ => stopped(text),
    }
}

fn stopped(text: &str) -> String {
    panic!("stopped at {text}")
}

pub fn values(number: u8) -> u8 {
    let limited = if number > 200 { panic!("{number} > 200") } else { number };
    let known: u8 = match number {
        0 => { panic!("zero") }
        _ => 1,
    };
    limited + known + if number == 200 { panic!("200") } else { 2 }
}

pub fn in_loop(numbers: &[u8]) -> u8 {
    let mut index = 0;
    loop {
        if numbers[index] == 0 {
            break;
        }
        if numbers[index] > 9 {
            panic!("{} at {index}", numbers[index]);
        }
        index += 1;
    }
    numbers[0]
}

fn checked(number: u8) -> u8 {
    println!("checked {number}");
    if number > 2 {
        panic!("more than 2");
    }
    number
}

pub fn before_print(a: u8, b: u8, width: usize) {
    println!("{} {}", checked(a), checked(b));
    println!("{:width$}|{}", checked(a), checked(b));
    eprintln!("{} {}", a, checked(a + b));
}

pub fn before_panic(a: u8) {
    panic!("{} {a}", checked(a));
}

pub fn consumed(form: u8, values: &[u8]) -> u8 {
    let mut less = values.iter().map(|value| {
        println!("less than {value}");
        *value - 1
    });
    match form {
        0 => values.iter().filter(|value| **value > 0).product(),
        1 => less.fold(0, |sum, value| sum + value),
        2 => less.count() as u8,
        3 => less.nth(1).unwrap_or(0),
        4 => less.nth(2).unwrap_or(0),
        5 => less.find(|value| *value > 20).unwrap_or(0),
        6 => less.max().unwrap_or(0),
        7 => {
            let keyed = less.min_by_key(|value| {
                println!("key of {value}");
                *value - 4
            });
            keyed.unwrap_or(0)
        }
        8 => less.rev().fold(0, |sum, value| sum + value),
        _ => less.position(|value| value > 100).unwrap_or(0) as u8,
    }
}
