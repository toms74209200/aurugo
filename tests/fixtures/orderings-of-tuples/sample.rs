fn told(a: u8) -> u8 {
    println!("told {a}");
    a
}

pub fn less(a: (u8, u8), b: (u8, u8)) -> bool {
    a < b
}

pub fn less_or_equal(a: (u8, u8, u8), b: (u8, u8, u8)) -> bool {
    a <= b
}

pub fn greater(a: &(u8, u8), b: &(u8, u8)) -> bool {
    a > b
}

pub fn greater_or_equal(a: &(char, (f64, String)), b: &(char, (f64, String))) -> bool {
    a >= b
}

pub fn single(a: (i8,), b: (i8,)) -> bool {
    a <= b
}

pub fn literals(a: u8, b: &str, c: char) -> bool {
    (a, b, c) <= (1, "b", 'c')
}

pub fn calls(a: u8) -> bool {
    (told(a), told(2)) > (told(3), a + 1)
}

pub fn changed(mut a: u8) -> bool {
    (a, 1)
        < (
            if a == 1 {
                a = 3;
                2
            } else {
                4
            },
            a,
        )
}

pub fn conditions(a: (u8, u8), sorted: &[(u8, u8)]) -> usize {
    let mut i = 0;
    while i < sorted.len() && sorted[i] < a {
        i += 1;
    }
    if a.0 == 1 && a > (0, 0) && !(a < (3, 4)) || a >= (7, 7) {
        i += 10;
    }
    i
}

pub fn known_later(x: u8) -> bool {
    let t = (1, 2.5);
    let u = (x, 1.5);
    t < u
}

pub fn generic<T: PartialOrd + Copy>(a: T, b: T) -> bool {
    (a, 1) < (b, 2)
}

pub fn largest(list: &[(u8, String)]) -> usize {
    let mut best = 0;
    for i in 0..list.len() {
        if list[i] > list[best] {
            best = i;
        }
    }
    best
}

pub fn guard(a: (u8, u8), b: (u8, u8)) -> u8 {
    match (a, b) {
        (x, y) if x < y => 1,
        (x, _) if x > (5, 5) => 2,
        _ => 3,
    }
}
