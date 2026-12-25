pub trait Numbers {
    fn numbers(self) -> String;
}

#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tiny {
    A = -128,
    B = -1,
    C,
    D = 127,
}

impl Numbers for Tiny {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Small {
    A,
    B = 127,
    C = 200u8,
    D = 255,
}

impl Numbers for Small {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(i16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Short {
    A = -32768,
    B = -1,
    C = 300,
    D = 0x7FFF,
}

impl Numbers for Short {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wide {
    A = 1,
    B = 0x8000,
    C,
    D = 65535,
}

impl Numbers for Wide {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plain {
    A = -2147483648,
    B = -129,
    C = 70_000,
    D = 2147483647,
}

impl Numbers for Plain {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    A = 255,
    B,
    C = 0x8000_0000,
    D = 4294967295,
}

impl Numbers for Count {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(i64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Long {
    A = -9223372036854775808,
    B = -4_294_967_297,
    C = 256,
    D = 9223372036854775807,
}

impl Numbers for Long {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Large {
    A = 3,
    B = 9223372036854775807,
    C,
    D = 18446744073709551615,
}

impl Numbers for Large {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(isize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offset {
    A = -9223372036854775808,
    B = -2isize,
    C,
    D = 128,
}

impl Numbers for Offset {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Index {
    A,
    B = 4294967296,
    C = 9223372036854775808,
    D,
}

impl Numbers for Index {
    fn numbers(self) -> String {
        let signed = format!("{} {} {} {} {}", self as i8, self as i16, self as i32, self as i64, self as isize);
        let unsigned = format!("{} {} {} {} {}", self as u8, self as u16, self as u32, self as u64, self as usize);
        signed + " " + &unsigned
    }
}

pub fn known_tiny() -> String {
    let a = format!("{} {} {} {} {} {}", Tiny::A as i8, Tiny::A as u8, Tiny::A as i32, Tiny::A as u32, Tiny::A as i64, Tiny::A as u64);
    let b = format!("{} {} {} {} {} {}", Tiny::B as i8, Tiny::B as u8, Tiny::B as i32, Tiny::B as u32, Tiny::B as i64, Tiny::B as u64);
    let c = format!("{} {} {} {} {} {}", Tiny::C as i8, Tiny::C as u8, Tiny::C as i32, Tiny::C as u32, Tiny::C as i64, Tiny::C as u64);
    let d = format!("{} {} {} {} {} {}", Tiny::D as i8, Tiny::D as u8, Tiny::D as i32, Tiny::D as u32, Tiny::D as i64, Tiny::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_small() -> String {
    let a = format!("{} {} {} {} {} {}", Small::A as i8, Small::A as u8, Small::A as i32, Small::A as u32, Small::A as i64, Small::A as u64);
    let b = format!("{} {} {} {} {} {}", Small::B as i8, Small::B as u8, Small::B as i32, Small::B as u32, Small::B as i64, Small::B as u64);
    let c = format!("{} {} {} {} {} {}", Small::C as i8, Small::C as u8, Small::C as i32, Small::C as u32, Small::C as i64, Small::C as u64);
    let d = format!("{} {} {} {} {} {}", Small::D as i8, Small::D as u8, Small::D as i32, Small::D as u32, Small::D as i64, Small::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_short() -> String {
    let a = format!("{} {} {} {} {} {}", Short::A as i8, Short::A as u8, Short::A as i32, Short::A as u32, Short::A as i64, Short::A as u64);
    let b = format!("{} {} {} {} {} {}", Short::B as i8, Short::B as u8, Short::B as i32, Short::B as u32, Short::B as i64, Short::B as u64);
    let c = format!("{} {} {} {} {} {}", Short::C as i8, Short::C as u8, Short::C as i32, Short::C as u32, Short::C as i64, Short::C as u64);
    let d = format!("{} {} {} {} {} {}", Short::D as i8, Short::D as u8, Short::D as i32, Short::D as u32, Short::D as i64, Short::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_wide() -> String {
    let a = format!("{} {} {} {} {} {}", Wide::A as i8, Wide::A as u8, Wide::A as i32, Wide::A as u32, Wide::A as i64, Wide::A as u64);
    let b = format!("{} {} {} {} {} {}", Wide::B as i8, Wide::B as u8, Wide::B as i32, Wide::B as u32, Wide::B as i64, Wide::B as u64);
    let c = format!("{} {} {} {} {} {}", Wide::C as i8, Wide::C as u8, Wide::C as i32, Wide::C as u32, Wide::C as i64, Wide::C as u64);
    let d = format!("{} {} {} {} {} {}", Wide::D as i8, Wide::D as u8, Wide::D as i32, Wide::D as u32, Wide::D as i64, Wide::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_plain() -> String {
    let a = format!("{} {} {} {} {} {}", Plain::A as i8, Plain::A as u8, Plain::A as i32, Plain::A as u32, Plain::A as i64, Plain::A as u64);
    let b = format!("{} {} {} {} {} {}", Plain::B as i8, Plain::B as u8, Plain::B as i32, Plain::B as u32, Plain::B as i64, Plain::B as u64);
    let c = format!("{} {} {} {} {} {}", Plain::C as i8, Plain::C as u8, Plain::C as i32, Plain::C as u32, Plain::C as i64, Plain::C as u64);
    let d = format!("{} {} {} {} {} {}", Plain::D as i8, Plain::D as u8, Plain::D as i32, Plain::D as u32, Plain::D as i64, Plain::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_count() -> String {
    let a = format!("{} {} {} {} {} {}", Count::A as i8, Count::A as u8, Count::A as i32, Count::A as u32, Count::A as i64, Count::A as u64);
    let b = format!("{} {} {} {} {} {}", Count::B as i8, Count::B as u8, Count::B as i32, Count::B as u32, Count::B as i64, Count::B as u64);
    let c = format!("{} {} {} {} {} {}", Count::C as i8, Count::C as u8, Count::C as i32, Count::C as u32, Count::C as i64, Count::C as u64);
    let d = format!("{} {} {} {} {} {}", Count::D as i8, Count::D as u8, Count::D as i32, Count::D as u32, Count::D as i64, Count::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_long() -> String {
    let a = format!("{} {} {} {} {} {}", Long::A as i8, Long::A as u8, Long::A as i32, Long::A as u32, Long::A as i64, Long::A as u64);
    let b = format!("{} {} {} {} {} {}", Long::B as i8, Long::B as u8, Long::B as i32, Long::B as u32, Long::B as i64, Long::B as u64);
    let c = format!("{} {} {} {} {} {}", Long::C as i8, Long::C as u8, Long::C as i32, Long::C as u32, Long::C as i64, Long::C as u64);
    let d = format!("{} {} {} {} {} {}", Long::D as i8, Long::D as u8, Long::D as i32, Long::D as u32, Long::D as i64, Long::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_large() -> String {
    let a = format!("{} {} {} {} {} {}", Large::A as i8, Large::A as u8, Large::A as i32, Large::A as u32, Large::A as i64, Large::A as u64);
    let b = format!("{} {} {} {} {} {}", Large::B as i8, Large::B as u8, Large::B as i32, Large::B as u32, Large::B as i64, Large::B as u64);
    let c = format!("{} {} {} {} {} {}", Large::C as i8, Large::C as u8, Large::C as i32, Large::C as u32, Large::C as i64, Large::C as u64);
    let d = format!("{} {} {} {} {} {}", Large::D as i8, Large::D as u8, Large::D as i32, Large::D as u32, Large::D as i64, Large::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_offset() -> String {
    let a = format!("{} {} {} {} {} {}", Offset::A as i8, Offset::A as u8, Offset::A as i32, Offset::A as u32, Offset::A as i64, Offset::A as u64);
    let b = format!("{} {} {} {} {} {}", Offset::B as i8, Offset::B as u8, Offset::B as i32, Offset::B as u32, Offset::B as i64, Offset::B as u64);
    let c = format!("{} {} {} {} {} {}", Offset::C as i8, Offset::C as u8, Offset::C as i32, Offset::C as u32, Offset::C as i64, Offset::C as u64);
    let d = format!("{} {} {} {} {} {}", Offset::D as i8, Offset::D as u8, Offset::D as i32, Offset::D as u32, Offset::D as i64, Offset::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

pub fn known_index() -> String {
    let a = format!("{} {} {} {} {} {}", Index::A as i8, Index::A as u8, Index::A as i32, Index::A as u32, Index::A as i64, Index::A as u64);
    let b = format!("{} {} {} {} {} {}", Index::B as i8, Index::B as u8, Index::B as i32, Index::B as u32, Index::B as i64, Index::B as u64);
    let c = format!("{} {} {} {} {} {}", Index::C as i8, Index::C as u8, Index::C as i32, Index::C as u32, Index::C as i64, Index::C as u64);
    let d = format!("{} {} {} {} {} {}", Index::D as i8, Index::D as u8, Index::D as i32, Index::D as u32, Index::D as i64, Index::D as u64);
    a + " " + &b + " " + &c + " " + &d
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum InOrder {
    First,
    Second(),
    Third {},
}

pub fn order_of(value: InOrder) -> u8 {
    match value {
        InOrder::First => InOrder::First as u8,
        InOrder::Second() => value as u8 + 10,
        other => other as u8 + InOrder::Third {} as u8 * 100,
    }
}

pub fn calculated(small: Small, tiny: Tiny) -> i32 {
    (small as i8 as i32) * 1000 + (tiny as u8 as i32) + (1 << (small as u32 % 8))
}

pub fn small_of(index: usize) -> Small {
    match index {
        0 => Small::A,
        1 => Small::B,
        2 => Small::C,
        _ => Small::D,
    }
}

pub fn is_last(first: Small, second: &Small) -> bool {
    first == Small::D && first != *second
}

pub fn listed(values: &[u8], small: Small) -> u8 {
    values[small as usize]
}
