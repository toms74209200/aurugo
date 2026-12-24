use std::collections::HashMap;

pub enum Shape {
    Square(u32),
    Rectangle { width: u32, height: u32 },
    Empty,
}

fn told(a: u8) -> u8 {
    println!("told {a}");
    a
}

pub fn fizz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

pub fn options(a: Option<u8>, b: Option<u8>) -> u8 {
    match (a, b) {
        (Some(x), Some(y)) => x + y,
        (Some(x), None) | (None, Some(x)) => x,
        (None, None) => 0,
    }
}

pub fn borrowed(a: &Option<String>, b: &Result<u8, String>) -> usize {
    match (a, b) {
        (Some(x), Ok(_)) => x.len(),
        (None, Err(e)) => e.len(),
        whole @ (_, Ok(n)) => *n as usize + if *whole.0 == None { 1 } else { 0 },
        _ => 100,
    }
}

pub fn shapes(a: &Shape, b: &Shape) -> u32 {
    match (a, b) {
        (Shape::Square(x), Shape::Square(y)) => x * y,
        (Shape::Rectangle { width: x, .. }, Shape::Square(y))
        | (Shape::Square(x), Shape::Rectangle { height: y, .. }) => x + y,
        (Shape::Empty, _) | (_, Shape::Empty) => 0,
        (Shape::Rectangle { width, .. }, Shape::Rectangle { height, .. }) => width * height,
    }
}

pub fn nested(a: u8, b: bool, c: (u8, u8)) -> u8 {
    match (a, (b, c)) {
        (0, _) => 0,
        (x, (true, (y, _))) if x > y => x,
        (_, inside @ (false, (_, 9))) => inside.1.0,
        (_, (_, (_, z))) => z,
    }
}

pub fn once(a: u8) -> u8 {
    let k = a;
    match (told(a), k, told(2), a + 1) {
        (3, _, _, x) => x,
        (.., 5) => 1,
        (x, ..) => x,
    }
}

pub fn unread(a: u8) -> u8 {
    let k = a;
    match (told(a), k) {
        _ => 1,
    }
}

pub fn guarded(mut a: u8, b: u8) -> u8 {
    match (a, b) {
        (0, _) => 1,
        (x, _)
            if {
                a += 1;
                a > 3
            } =>
        {
            x
        }
        (x, y) => x + y + a,
    }
}

pub fn changed(mut a: u8) -> u8 {
    match (a, {
        a += 1;
        a
    }) {
        (1, x) => x * 10,
        (x, y) => {
            a = 50;
            x + y + a
        }
    }
}

pub fn texts(name: &str, list: &[u8]) -> u8 {
    match (name, list.len(), list[0]) {
        ("a", 1, _) => 1,
        (_, 2..=3, n @ 4..) => n,
        ("b" | "c", ..) => 2,
        _ => 3,
    }
}

pub fn numbers(a: i64, c: char) -> i64 {
    match (a, c, 1.5, true, ()) {
        (-1, 'a', ..) => 1,
        (..=-2, _, 1.0..2.0, ..) => 2,
        (_, _, x, true, ()) => a + x as i64,
        (_, _, _, false, _) => 4,
    }
}

pub fn one(a: u8) -> u8 {
    match (a,) {
        (0,) => 1,
        (b,) => b,
    }
}

pub fn swapped(a: u8, b: u8) -> u8 {
    let (a, b) = (b, a);
    let (mut lo, mut hi) = (0, told(b));
    lo += a;
    hi += lo;
    lo * 10 + hi
}

pub fn holes(a: u8) -> u8 {
    let (x, _) = (told(a), told(20));
    let (y, .., z) = (a, told(30), x);
    let ((p, q), r) = ((x, y), z);
    let (_, _) = (a, told(40));
    let ((1 | _, s), (..)) = ((a, q), (1, told(50)));
    p + q + r + s
}

pub fn whole(a: u8) -> u8 {
    let t @ (x, _) = (a, told(a));
    let (inside @ (y, _), z) = ((x, 1), 2);
    t.1 + inside.0 + inside.1 + y + z
}

pub fn typed(a: u8) -> u64 {
    let (x, none): (u64, Option<u64>) = (1, None);
    let (later, list) = (2, Vec::new());
    let list: Vec<u64> = list;
    match (none, later) {
        (Some(v), _) => v,
        (None, n) => x + n + a as u64 + list.len() as u64,
    }
}

pub fn first_change(mut x: u8) -> u8 {
    let (a, b) = (x, {
        x += 1;
        x
    });
    a * 10 + b
}

pub fn early(x: Option<u8>) -> Option<u8> {
    let (a, b) = (told(1), x?);
    Some(a + b)
}

pub fn joined(s: String, t: String) -> String {
    let (a, b) = (s, t);
    let (c, d) = (&a, &b);
    let (mut c, d) = (c.clone(), d);
    c += "!";
    match (c, a) {
        (c, a) if c == a => c,
        (mut c, a) => {
            c += &a;
            c + d
        }
    }
}

pub fn branches(c: bool) -> u8 {
    let (a, b) = if c { (1, 2) } else { (3, 4) };
    let n = match (a, c) {
        (1, true) => 5,
        (_, false) => return 6,
        _ => 7,
    };
    a + b + n
}

pub fn walked(m: &HashMap<u8, (u8, u8)>) -> u32 {
    let mut n = 0;
    for (k, ..) in m {
        n += *k as u32;
    }
    for (.., (a, _)) in m {
        n += *a as u32;
    }
    for entry @ (_, x) in m {
        n += (x.1 + *entry.0) as u32;
    }
    for (_, _) in m {
        n += 1;
    }
    n
}
