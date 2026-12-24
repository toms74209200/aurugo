pub struct Pair {
    pub first: u8,
    pub second: (u8, String),
}

impl Pair {
    pub fn turn(&mut self) {
        (self.first, self.second.0) = (self.second.0, self.first);
    }
}

fn told(a: u8) -> u8 {
    println!("told {a}");
    a
}

fn parts() -> (u8, (String, u8)) {
    println!("parts");
    (1, ("new".to_string(), 2))
}

pub fn swapped(mut a: u8, mut b: u8) -> u8 {
    (a, b) = (b, a + 1);
    a * 10 + b
}

pub fn fibonacci(n: u32) -> u64 {
    let (mut a, mut b) = (0, 1);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

pub fn greatest_divisor(mut a: u32, mut b: u32) -> u32 {
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub fn places(mut pair: Pair, mut list: Vec<u8>) -> Pair {
    let mut i = 0;
    (pair.first, (pair.second.1, list[1])) = parts();
    (i, list[i], pair.second.0) = (2, told(7), list[1]);
    pair.first += list[0] + list[2] * 2 + i as u8;
    pair
}

pub fn assigned_later(c: bool) -> u8 {
    let a;
    let b;
    let e;
    if c {
        ((a, b), e) = ((1, told(2)), 3);
    } else {
        (a, (b, e)) = (4, (5, 6));
    }
    (a + b, e).0 * e
}

pub fn chosen(c: Option<u8>) -> Option<u8> {
    let mut a = 1;
    let mut b = 2;
    (a, b) = match c {
        Some(0) => (b, a),
        Some(n) => (n, n),
        None => return None,
    };
    (a,) = (a * 10 + b + c?,);
    Some(a)
}
