#[derive(Clone, Copy)]
pub struct Limits {
    pub first: u8,
    pub last: u8,
}

pub struct Turns {
    pub count: u32,
    pub last: Option<u8>,
}

pub fn excluded_i8(a: i8, b: i8) -> Option<i8> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_i8(a: i8, b: i8) -> Option<i8> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_i16(a: i16, b: i16) -> Option<i16> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_i16(a: i16, b: i16) -> Option<i16> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_i32(a: i32, b: i32) -> Option<i32> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_i32(a: i32, b: i32) -> Option<i32> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_i64(a: i64, b: i64) -> Option<i64> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_i64(a: i64, b: i64) -> Option<i64> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_isize(a: isize, b: isize) -> Option<isize> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_isize(a: isize, b: isize) -> Option<isize> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_u8(a: u8, b: u8) -> Option<u8> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_u8(a: u8, b: u8) -> Option<u8> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_u16(a: u16, b: u16) -> Option<u16> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_u16(a: u16, b: u16) -> Option<u16> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_u32(a: u32, b: u32) -> Option<u32> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_u32(a: u32, b: u32) -> Option<u32> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_u64(a: u64, b: u64) -> Option<u64> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_u64(a: u64, b: u64) -> Option<u64> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn excluded_usize(a: usize, b: usize) -> Option<usize> {
    let mut last = None;
    for i in a..b {
        last = Some(i);
    }
    last
}

pub fn included_usize(a: usize, b: usize) -> Option<usize> {
    let mut last = None;
    for i in a..=b {
        last = Some(i);
    }
    last
}

pub fn below(a: u8) -> u8 {
    let mut sum = 0;
    for i in 0..a {
        sum += i;
    }
    sum
}

pub fn every_byte() -> Turns {
    let mut turns = Turns { count: 0, last: None };
    for i in 0..=255u8 {
        turns.count += 1;
        turns.last = Some(i);
    }
    turns
}

pub fn every_signed_byte() -> i32 {
    let mut count = 0;
    for i in -128..=127i8 {
        if i != 0 {
            count += 1;
        }
    }
    count
}

pub fn negative_literals() -> i64 {
    let mut product = 1;
    for i in -5..=-1 {
        product *= i;
    }
    for i in -3..3 {
        product -= i;
    }
    product
}

pub fn without_variable(a: u32) -> u32 {
    let mut b = 0;
    for _ in 0..a {
        b += 1;
    }
    for _ in 5..a {
        b += 2;
    }
    for _ in 7..=a {
        b += 3;
    }
    for _unused in 9..=a {
        b += 4;
    }
    for _unused in 0..a {
        b += 5;
    }
    b
}

pub fn bounds_evaluated_once(mut a: u8, mut b: u8) -> Turns {
    let mut turns = Turns { count: 0, last: None };
    for i in a..b {
        a += 1;
        b -= 1;
        turns.count += 1;
        turns.last = Some(i);
    }
    for i in 0..b {
        b = 200;
        turns.count += 1;
        turns.last = Some(i);
    }
    for i in a..=b {
        b = 0;
        turns.count += 1;
        turns.last = Some(i);
    }
    turns
}

pub fn fields_as_bounds(mut a: Limits) -> u8 {
    let mut b = 0;
    for i in a.first..=a.last {
        b = i;
    }
    for i in a.first..a.last {
        a.last = i;
    }
    b / 2 + a.last / 2
}

pub fn changed_variable(a: u8, b: u8) -> u8 {
    let mut sum = 0;
    for mut i in 0..b {
        i /= 2;
        sum += i;
    }
    for mut i in a..b {
        i /= 3;
        sum += i;
    }
    for mut i in a..=b {
        if i == 255 {
            sum = 0;
        }
        i /= 5;
        sum += i;
    }
    sum
}

pub fn variable_only_written(a: u8) -> u8 {
    let mut b = 0;
    for mut i in 0..a {
        i = 2;
        b += 1;
    }
    for mut i in 1..a {
        i = 2;
        b += 1;
    }
    b
}

pub fn shadowed_variable(i: u8) -> u8 {
    let mut sum = 0;
    for i in i..i + 3 {
        for i in 0..i {
            let i = i / 2;
            sum = i;
        }
        sum += i / 2;
    }
    sum + i / 2
}

pub fn names_of_the_clause(next: u8, end: u8, more: u8) -> u8 {
    let mut last = 0;
    for mut i in next..=end / 2 {
        i /= 2;
        let next = i;
        let end = next / 2;
        last = next / 2 + end + more / 4;
    }
    last + next / 4
}

pub fn left_and_continued(a: u8, b: u8) -> u8 {
    let mut sum = 0;
    'rows: for i in 0..=a {
        for j in i..=b {
            match j % 7 {
                0 => continue,
                1 => break,
                2 => continue 'rows,
                3 => {
                    if i == 50 {
                        break 'rows;
                    }
                }
                _ => sum = i / 2 + j / 2,
            }
        }
        if i == 90 {
            return 1;
        }
    }
    sum
}

pub fn limit(a: u8) -> Option<u8> {
    if a > 100 { None } else { Some(a * 2) }
}

pub fn bounds_with_statements(a: u8, b: u8) -> Option<u8> {
    let mut c = a;
    let mut turns = 0;
    for _ in c..=({ c /= 2; limit(b)? }) {
        turns = c;
        c /= 2;
    }
    for i in limit(b)?..100 {
        turns = i;
    }
    Some(turns)
}

pub fn bounds_that_stop(a: u8, b: u8) -> u8 {
    let mut last = 0;
    for i in a - 10..b + 10 {
        last = i;
    }
    last
}

pub fn first_divisor(a: u32) -> u32 {
    for i in 2..a {
        if a % i == 0 {
            return i;
        }
    }
    a
}

pub fn length_as_a_bound(text: &str) -> usize {
    let mut sum = 0;
    for i in 0..text.len() {
        sum += i;
    }
    sum
}
