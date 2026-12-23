pub struct Limits<'a> {
    pub low: &'a i32,
    pub high: Option<&'a i32>,
}

fn larger<'a>(a: &'a u8, b: &'a u8) -> &'a u8 {
    if a < b { b } else { a }
}

fn both(a: &bool, b: &bool) -> bool {
    *a && *b
}

pub fn largest(values: &[u8]) -> u8 {
    let mut largest = &0;
    for value in values {
        largest = larger(largest, value);
    }
    *larger(largest, &7)
}

pub fn same(a: u8, b: bool) -> bool {
    &a == &3 && both(&b, &true) || &a == &4 && !both(&b, &(a == 3))
}

pub fn before_the_change(mut a: i8) -> i8 {
    let b = *&a;
    let c = &a;
    let d = c.clone() - 1;
    a += &2;
    &a * &b + -&d + (&3 + &4) + *&5 / &2
}

pub fn between(limits: &Limits, a: i32) -> bool {
    match limits.high {
        Some(high) => limits.low <= &a && &a <= high,
        None => a >= *limits.low,
    }
}

pub fn named(a: &u8) -> &str {
    match a {
        0 => "zero",
        1 | 2 => "few",
        _ => "many",
    }
}
