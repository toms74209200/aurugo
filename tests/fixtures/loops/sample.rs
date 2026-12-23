#[derive(Clone, Copy, PartialEq)]
pub enum Step {
    Stop,
    Skip,
    Back(u8),
}

#[derive(Clone, Copy)]
pub struct Counter {
    pub number: u8,
    pub limit: Option<u8>,
}

pub fn less(a: u8, b: u8) -> Option<u8> {
    if a >= b { Some(a - b) } else { None }
}

pub fn largest_divisor(a: u32, b: u32) -> u32 {
    let mut a = a;
    let mut b = b;
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    a
}

pub fn sum(limit: u8) -> u8 {
    let mut a = 0;
    let mut sum = 0;
    loop {
        a += 1;
        if a > limit {
            break;
        }
        if a % 3 == 0 {
            continue;
        }
        sum += a;
    }
    sum
}

pub fn value_of_break(a: u8) -> u8 {
    let mut b = a;
    let c = loop {
        b /= 2;
        if b < 10 {
            break b * 3;
        } else if b == 50 {
            break if a == 100 { 1 } else { 2 };
        }
    };
    c + loop { break { b += 1; b } }
}

pub fn returned_from_loops(a: u8) -> u8 {
    let mut b = a;
    loop {
        b += 1;
        loop {
            if b % 7 == 0 {
                return b;
            }
            b += 3;
            if b % 5 == 0 {
                break;
            }
        }
    }
}

pub fn value_at_the_end(a: u8) -> Option<u8> {
    let mut b = a;
    loop {
        match b % 4 {
            0 => break Some(b),
            1 => break less(b, 100),
            2 => break None,
            _ => b += 1,
        }
    }
}

pub fn left_from_a_match(mut a: u8, step: Step) -> u8 {
    let mut turns = 0;
    while a > 5 {
        turns += 1;
        a -= 3;
        match step {
            Step::Stop => break,
            Step::Skip => {
                a -= 1;
                if a % 2 == 0 {
                    continue;
                }
            }
            Step::Back(b) => {
                if a < b {
                    break;
                }
                a -= b;
                continue;
            }
        }
        match less(a, 40) {
            Some(b) => {
                if b == 0 {
                    break;
                }
                a = b;
            }
            None => continue,
        }
        a -= 1;
    }
    turns * 100 + a
}

pub fn labels(a: u8, b: u8) -> u8 {
    let mut c = 0;
    'outer: while c < 200 {
        c += 1;
        let mut d = 0;
        'inner: loop {
            d += 1;
            if d == b {
                continue 'outer;
            }
            match c * d {
                12 => break 'outer,
                15 => break 'inner,
                20 => break,
                24 => continue 'inner,
                e => {
                    if e > a {
                        break 'outer;
                    }
                }
            }
            c += 1;
        }
        c += 2;
    }
    c
}

pub fn value_with_a_label(a: u8) -> u8 {
    let mut b = a;
    'range: loop {
        b = loop {
            if b == 13 {
                break 'range 1;
            }
            if b % 2 == 1 {
                break b - 1;
            }
            b /= 2;
            if b == 0 {
                break 'range 0;
            }
        };
    }
}

pub fn condition_with_statements(mut a: u8) -> u8 {
    let mut turns = 0;
    while { a -= 1; a % 5 != 0 } && { turns += 1; turns < 4 } {
        if a % 2 == 0 {
            continue;
        }
        turns += 0;
    }
    a + turns
}

pub fn condition_with_a_question(a: u8, b: u8) -> Option<u8> {
    let mut c = a;
    let mut turns = 0;
    while less(c, b)? > 3 {
        c -= 2;
        turns += 1;
    }
    Some(turns)
}

pub fn condition_with_a_label(a: u8) -> u8 {
    let mut b = a;
    'one: while { if b == 9 { break 'one } b > 3 } {
        b -= 3;
    }
    b
}

pub fn fields(mut a: Counter) -> Counter {
    while a.limit != Some(a.number) {
        a.number += 1;
        a.limit = match a.limit {
            Some(b) => {
                if b > 100 {
                    Some(b - 2)
                } else {
                    a.limit
                }
            }
            None => break,
        };
    }
    a
}

pub fn assigned_in_a_loop(a: u8) -> u8 {
    let b;
    let mut c = a;
    loop {
        if c > 50 {
            b = c;
            break;
        }
        c = c * 2 + 1;
    }
    b
}

pub fn without_end(a: bool) {
    while true {
        if a {
            return;
        }
        loop {
            break;
        }
        return without_end(true);
    }
}

pub fn unused_value(a: u8) -> Option<u8> {
    let mut b = a;
    loop {
        b += 10;
        if b > 100 { break Some(b); }
    };
    loop {
        b -= 1;
        if b % 10 == 0 { break less(b, 1) }
    }?;
    Some(b)
}
