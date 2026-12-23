#[derive(Clone, Copy)]
pub struct Total {
    pub last: Option<&'static Entry>,
    pub sum: i8,
    pub limit: Limit,
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub total: Total,
    pub number: i8,
}

#[derive(Clone, Copy)]
pub struct Limit {
    pub most: i8,
}

pub fn added(mut a: i8, b: i8) -> i8 {
    a += b;
    a
}

pub fn subtracted(mut a: i8, b: i8) -> i8 {
    a -= b;
    a
}

pub fn multiplied(mut a: i8, b: i8) -> i8 {
    a *= b;
    a
}

pub fn divided(mut a: i8, b: i8) -> i8 {
    a /= b;
    a
}

pub fn remainder(mut a: i8, b: i8) -> i8 {
    a %= b;
    a
}

pub fn by_literals(mut a: i8) -> i8 {
    a /= -3;
    a *= 2;
    a %= 5;
    a /= -1;
    a -= -1;
    a
}

pub fn value_first(mut a: i8, b: i8) -> i8 {
    a += { a = b; 2 };
    a -= if a > 5 { a = 1; b } else { a -= 1; a };
    a
}

pub fn option_first(mut a: i8, b: Option<i8>) -> Option<i8> {
    a += b? * 2;
    a *= { a = b?; 3 };
    Some(a)
}

pub fn in_fields(mut a: Entry, b: &Option<i8>) -> Entry {
    match b {
        Some(c) => a.number += c,
        None => {}
    }
    a.total.sum -= a.number;
    a.total.limit.most *= a.total.sum + { a.total.sum = 1; 1 };
    a.total.limit.most %= 7;
    a.number /= a.total.limit.most;
    a
}

pub fn of_a_reference(mut a: i8, b: &Entry) -> i8 {
    a += b.number;
    a -= b.total.sum;
    a
}

pub fn typed_later(a: u16) -> u16 {
    let mut b = 65_000;
    b += 500;
    b += a;
    b
}

pub fn never_read(a: i8) -> i8 {
    let mut b = a;
    b += 100;
    a
}
