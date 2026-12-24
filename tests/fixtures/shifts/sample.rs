pub struct Mask {
    pub bits: Vec<u8>,
    pub count: i16,
}

fn told(name: &str, value: u32) -> u32 {
    println!("{name} is {value}");
    value
}

pub fn left_of_i8(a: i8, count: u32) -> i8 {
    a << count
}

pub fn right_of_i8(a: i8, count: i64) -> i8 {
    a >> count
}

pub fn left_of_u8(a: u8, count: i8) -> u8 {
    a << count
}

pub fn right_of_u16(a: u16, count: isize) -> u16 {
    a >> count
}

pub fn left_of_i32(a: i32, count: i32) -> i32 {
    a << count
}

pub fn right_of_i64(a: i64, count: u8) -> i64 {
    a >> count
}

pub fn left_of_u64(a: u64, count: usize) -> u64 {
    a << count
}

pub fn left_of_usize(a: usize, count: u64) -> usize {
    a << count
}

pub fn right_of_isize(a: isize, count: i16) -> isize {
    a >> count
}

pub fn literal_counts(a: u8, b: i16) -> i16 {
    b << 0 ^ b << 9 ^ b >> 15 ^ b >> 3u8 | { let c = a << 7 | a >> 7i64; if c > 128 { 1 } else { 2 } }
}

pub fn too_large(a: u8) -> u8 {
    a << 8
}

pub fn far_too_large(a: u8) -> u8 {
    a >> 18446744073709551615u64
}

pub fn negative_count(a: u8) -> u8 {
    a >> -1
}

pub fn literal_values(count: u32) -> u64 {
    (1 << count) | (!0 >> count) ^ 1 << 40
}

pub fn masks(a: u8) -> u8 {
    a & (1 << 3 | 1 << 7) ^ !(1 << 3) | 200 >> 3 | 3 << 7
}

pub fn unsigned_limits() -> Vec<u64> {
    vec![1 << 31, 1 << 32, 1 << 63, 3 << 63, (1 << 31usize) as u64, (1usize << 31) as u64, (1usize << 32) as u64]
}

pub fn signed_limits() -> Vec<i8> {
    vec![1 << 6, 1 << 7, -1 << 7, -2 << 7, -128 >> 7, -128 << 0, 127 << 0, !(1 << 6), !(-1 << 7), 1 << 6 ^ -1 << 7]
}

pub fn wide_signed_limits() -> Vec<i64> {
    vec![1 << 62, 1 << 63, -1 << 63, (1 << 31) as i64, (-1 << 31) as i64, (-1isize << 31) as i64, (-1isize << 32) as i64]
}

pub fn casts_of_constants() -> Vec<u8> {
    vec![(1 << 3) as u8, (1 << 8) as u8, (-1i8 << 7) as u8, (1u16 << 9 | 1 << 2) as u8, !(1i32 << 3) as u8]
}

pub fn sum_of_constants() -> u16 {
    (1 << 7) + 200
}

pub fn overflowing_sum() -> u8 {
    (1 << 7) + 200
}

pub fn overflowing_product() -> i8 {
    (1 << 6) * 2
}

pub fn negated_limit() -> i8 {
    -(-1 << 7)
}

pub fn quotients(a: u8) -> u8 {
    a / (8 >> 2) + (1 << 6) / 4
}

pub fn shifted_twice() -> u8 {
    1 << 6 << 2 | 1 << (1 << 1)
}

pub fn conditions(a: u8) -> i32 {
    let mut count = 0;
    let step = 1 << 4;
    while count < 1 << 6 {
        count += step;
    }
    for value in 0..1 << 2 {
        count += value;
    }
    if 1u8 << 3 == 8 {
        count += 1;
    }
    match 1 << 1 {
        2 if a > 1 << 2 => count,
        2u8 => -count,
        _ => 0,
    }
}

pub fn precedence(a: u32, b: u32) -> bool {
    a << 2 + 1 | b >> 1 << 2 & 7 ^ a * 2 >> 1 < b << 3 - 1 && a & 1 << 4 == a >> 2 & b || !a >> 3 > 1
}

pub fn of_references(a: &u32, b: &u8) -> u32 {
    a << b | *a >> *b | a << &2 | &1 << b
}

pub fn in_order(a: u32, b: u32) -> u32 {
    told("value", a) << told("count", b) >> told("other count", a)
}

pub fn blocks(a: u32, b: u32) -> u32 {
    let mut c = a;
    c << { c = told("changed", b); c } | match b {
        1 => 2,
        _ => c,
    } >> if a > 1 { told("in a condition", 1) } else { 0 }
}

pub fn compound(mut a: u8, b: i32) -> u8 {
    a <<= 1;
    a >>= 2u8;
    a <<= b;
    a >>= &b;
    a
}

pub fn compound_signed(mut a: i8, count: &u8) -> i8 {
    a <<= count;
    a >>= *count;
    a >>= 1;
    a
}

pub fn compound_places(mut a: Mask, b: usize) -> Mask {
    a.bits[b] <<= a.count;
    a.count >>= a.bits[b];
    a.bits[0] >>= { a.bits[0] = 255; 3 };
    a.bits[b] <<= told("count", 1);
    a
}

impl Mask {
    pub fn shift(&mut self, count: u32) -> i16 {
        self.count <<= count;
        self.count
    }
}

pub fn index(values: &[u8], count: usize) -> u8 {
    let filled = vec![count as u8; 1 << 2];
    filled[8 >> 2] ^ values[1 << 1] ^ values[count >> 1] ^ values[1 << count]
}

pub fn typed_later(values: &[u16]) -> u16 {
    let mut found = None;
    let mut count = None;
    for value in values {
        match found {
            Some(last) => {
                let next = last << 1 | value >> 1;
                found = Some(next);
            }
            None => found = Some(*value),
        }
        match count {
            Some(last) => {
                let next = value >> last;
                if next == 0 {
                    return next;
                }
                count = Some(last << 1);
            }
            None => count = Some(1i8),
        }
    }
    match found {
        Some(last) => last,
        None => 0,
    }
}
