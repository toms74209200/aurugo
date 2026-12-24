pub fn of_i8(a: i8) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_u8(a: u8) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_i16(a: i16) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_u16(a: u16) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_i32(a: i32) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_u32(a: u32) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_i64(a: i64) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_u64(a: u64) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_isize(a: isize) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

pub fn of_usize(a: usize) -> String {
    let small = format!("{} {} {} {} {} {}", a as i8, a as u8, a as i16, a as u16, a as i32, a as u32);
    let large = format!("{} {} {} {}", a as i64, a as u64, a as isize, a as usize);
    small + " " + &large
}

fn told(value: i32) -> i32 {
    println!("told {value}");
    value
}

pub fn of_bool(a: bool, b: i16) -> i32 {
    a as i32 * 100 + (b < 3) as i32 * 10 + (!a as u8 - false as u8) as i32
}

pub fn of_literals(a: u8) -> u64 {
    let wrapped = (300i32 as u8 ^ -1i32 as u8) as u64 + (-2i8 as u16) as u64;
    let folded = ((200 + 100) as u8 | (7 & 1025) as u8 | !0i16 as u8 & 9) as u64;
    let typed = 3000000000 as u64 + !0 as u32 as u64 + { 4000000000 } as u64
        + { let more = a as i32 * 2; if more > 3 { told(more); } 5000000000 } as u64;
    let same = 7u8 as u8 + 5 as u8 as i8 as u8 + a / 2;
    wrapped + folded + typed + same as u64
}

pub fn chains(a: i32) -> i32 {
    a as u8 as i8 as i32 + a as i16 as u32 as i32 % 1000
}

pub fn precedence(a: i32, b: u8) -> bool {
    -a as u8 == b && !a as u8 != b || (a as usize) < b as usize * 2 || a as i64 - b as i64 > 7 as i64
}

pub fn with_bits(a: u32, b: u8) -> u64 {
    (a as u64) << 32 | (b as u64) << 8 | !b as u64 & a as u64 ^ (a >> 28) as u64
}

pub fn counts(a: u32, b: u64) -> u32 {
    a << (b as u8 & 31) >> (b % 7) as i8 as usize
}

pub fn of_references(a: &i32, b: &[u16]) -> i64 {
    let mut sum = *a as i64;
    for value in b {
        sum += *value as i16 as i64;
    }
    sum
}

pub fn indexes(values: &[u8], index: i32) -> u8 {
    values[index as usize] ^ values[(index & 1) as usize] ^ values[1 as usize]
}

pub fn lengths(text: &str, values: &[u8]) -> i32 {
    text.len() as i32 - values.len() as i32
}

pub fn target_from_the_type(a: u32) -> u8 {
    let small: u16 = a as _;
    let mut sum = -1i64;
    sum = a as _;
    small as u8 ^ sum as u8 ^ rounded(a as _)
}

fn rounded(a: u8) -> u8 {
    a / 10 * 10
}

pub fn typed_later(values: &[u32], limit: i16) -> i16 {
    let mut last = None;
    let mut sum = 0;
    let count = 3;
    for value in values {
        match last {
            Some(before) => {
                let small = before as u8;
                sum += small as i16;
            }
            None => sum = limit,
        }
        last = Some(*value);
    }
    let whole: u64 = count;
    sum % 1000 + count as i16 + whole as i16
}

pub fn effects(a: i32) -> u8 {
    told(a) as u8 ^ { told(a + 1); a >> 1 } as u8 ^ if a > 3 { told(-1) } else { -300 } as u8
}

pub fn compound(mut a: u8, b: i32) -> u8 {
    a ^= b as u8;
    a /= 2;
    a += (b > 200) as u8;
    a <<= (b & 1) as u8;
    a
}

pub fn in_a_match(a: i32) -> u8 {
    match a as u8 {
        0 => 100,
        b if b as i8 as i32 == a => 1,
        b => b / 2,
    }
}
