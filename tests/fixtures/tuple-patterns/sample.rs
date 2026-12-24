use std::collections::HashMap;

pub enum Entry {
    A((u8, bool)),
    B,
}
pub fn first((a, _): (u8, u8)) -> u8 {
    a
}
pub fn nested(((a, b), c): ((u8, u8), u8), &(d, ref e): &(u8, String)) -> usize {
    (a + b + c + d) as usize + e.len()
}
pub fn lets(t: (u8, u8, u8, u8), s: &(String, u8)) -> u8 {
    let (a, .., d) = t;
    let (.., e) = t;
    let (f, ..) = t;
    let (..) = t;
    let (g, h, ..) = t;
    let (mut x, y) = divmod(a, d);
    x += 1;
    let (name, n) = s;
    let (o,) = (3,);
    let () = nothing();
    x + y + e + f + g + h + o + n + name.len() as u8
}
fn nothing() {
    println!("nothing");
}
fn divmod(a: u8, b: u8) -> (u8, u8) {
    (a / b, a % b)
}
pub fn matched(t: (u8, Option<u8>)) -> u8 {
    match t {
        (0, _) => 1,
        (a, Some(b)) if a == b => 2,
        (1 | 2, None) => 3,
        whole @ (_, Some(4..=9)) => whole.0,
        (.., None) => 5,
        (a, Some(b)) => a + b,
    }
}
pub fn in_enum(e: &Entry, o: Option<(u8, &str)>) -> u8 {
    let a = match e {
        Entry::A((n, true)) => *n,
        Entry::A((_, false)) => 1,
        Entry::B => 0,
    };
    match o {
        Some((n, "a")) => n + a,
        Some((0, _)) | None => a,
        Some((n, _)) => n,
    }
}
pub fn over(v: &[(u8, String)], w: Vec<((u8, u8), u8)>) -> usize {
    let mut n = 0;
    for (a, b) in v {
        n += b.len() + *a as usize;
    }
    for &(a, _) in v {
        n += a as usize;
    }
    for ((a, _), c) in w {
        n += (a + c) as usize;
    }
    n
}
pub fn maps(m: &HashMap<u8, u8>, o: HashMap<(u8, u8), (u8, u8)>) -> u32 {
    let mut n = 0;
    for (k, v) in m {
        n += *k as u32 * *v as u32;
    }
    for entry in m {
        n += *entry.0 as u32;
    }
    for (k, ..) in m {
        n += *k as u32;
    }
    for (..) in m {
        n += 1;
    }
    for _ in m {
        n += 1;
    }
    for ((a, b), (c, d)) in &o {
        n += (a + b + c * d) as u32;
    }
    for e @ (_, (c, _)) in o {
        n += (c + e.0.1) as u32;
    }
    n
}
pub fn unknown() -> u8 {
    let t = None;
    let r = match t {
        Some((a, 1)) => a,
        Some((_, _)) => 2,
        None => 3u8,
    };
    let _u: Option<(u8, u8)> = t;
    r
}

pub struct Named {
    pub pair: (u8, Option<(i32, char)>),
}

pub fn in_struct(named: &Named) -> i32 {
    match named {
        Named { pair: (0, _) } => 0,
        Named {
            pair: (_, Some((n, 'a'..='z'))),
        } => *n,
        Named { pair: (n, _) } => *n as i32,
    }
}

pub fn deep(t: &((u8, (u8, u8)), Option<(u8, u8)>)) -> u8 {
    let &((a, (_, b)), _) = t;
    match t {
        ((1 | 3, (c, _)), None) | ((c, _), Some((_, 5))) => c + 100,
        (inside @ (_, (7, ..)), _) => inside.0 + inside.1.1,
        _ => a + b,
    }
}

pub fn changed(mut t: (u8, Vec<u8>)) -> (u8, Vec<u8>) {
    let (mut a, mut list) = t.clone();
    a += 1;
    list.push(a);
    t.0 = a;
    let (b, _) = &t;
    list.push(*b);
    (t.0, list)
}

pub fn units(list: Vec<((), u8)>) -> u8 {
    let mut n = 0;
    for ((), a) in list {
        match ((), a).0 {
            () => n += a,
        }
    }
    n
}

pub fn generic<A: Clone, B>((a, b): (A, B)) -> (B, (A, A)) {
    (b, (a.clone(), a))
}
