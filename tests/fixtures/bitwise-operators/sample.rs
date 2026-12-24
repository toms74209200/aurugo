pub struct Flags {
    pub rows: Vec<u16>,
    pub is_set: bool,
}

fn told(name: &str, value: bool) -> bool {
    println!("{name} is {value}");
    value
}

fn counted(name: &str, value: u8) -> u8 {
    println!("{name} is {value}");
    value
}

pub fn precedence(a: u8, b: u8, c: u8) -> u8 {
    a | b ^ c & a | (a ^ b) & (b | c) ^ (a | (b | c))
}

pub fn with_arithmetic(a: u8, b: u8) -> u8 {
    a / 16 + b % 16 & 7 | b / 3 * 2 & a ^ (a & 1) + 2
}

pub fn compared(a: u8, b: u8) -> bool {
    a & b == b && a | b != 255 || !a == b || a ^ b > a & !b
}

pub fn complements(a: i16, b: i16) -> i16 {
    !a & b | a & !b ^ !(a | b) ^ !!a & !-7
}

pub fn of_literals(a: u8) -> u8 {
    a & (1 | 6) ^ !0 & (!5 ^ 1 | 64)
}

pub fn of_signed_literals(a: i64) -> i64 {
    a & !0 ^ (-1 & 255) | -256 ^ 3
}

pub fn of_references(a: &u32, b: &u32) -> u32 {
    a & b | *a ^ 5 & *b | &!b & &(a ^ 9) ^ !*a
}

pub fn literal_index(values: &[u8]) -> u8 {
    values[1 | 2] ^ values[!0 & 1]
}

pub fn index_of_all_bits(values: &[u8]) -> u8 {
    values[!0]
}

pub fn index_of_some_bits(values: &[u8], a: usize) -> u8 {
    values[a & 3] | values[a ^ a]
}

pub fn of_bools(a: bool, b: bool, c: bool) -> bool {
    a & b | c ^ a & !c ^ (a | b) == (b | c)
}

pub fn both_sides(a: bool, b: bool) -> bool {
    let both = told("left of &", a) & told("right of &", b);
    let either = told("left of |", a) | told("right of |", b);
    let different = told("left of ^", a) ^ told("right of ^", b);
    let grouped = told("first", a) | told("second", b) & told("third", a) ^ told("fourth", b);
    if both & told("in a condition", either) {
        return different;
    }
    grouped
}

pub fn blocks_on_the_right(a: bool, b: bool) -> bool {
    told("before a block", a) & {
        let c = told("in a block", b);
        !c
    } | match b {
        true => told("in a match", a),
        false => a,
    }
}

pub fn never_skipped(a: bool, values: &[bool]) -> bool {
    a & values[3]
}

pub fn skipped(a: bool, values: &[bool]) -> bool {
    a && values[3]
}

pub fn order_of_integers(a: u8, b: u8, values: &[u8]) -> u8 {
    counted("first", a) & counted("second", b) | values[7] ^ counted("third", a)
}

pub fn compound(mut a: u8, b: &u8) -> u8 {
    a &= 0b1111_1100;
    a |= b;
    a ^= *b & 3 | 1;
    a |= counted("value", a) & 15;
    a ^= !a;
    a
}

pub fn compound_bools(mut a: bool, b: bool, c: &bool) -> bool {
    a &= b;
    a |= told("value of |=", a);
    a ^= told("value of ^=", b);
    a &= told("value of &=", *c);
    a |= c;
    a
}

pub fn compound_places(mut a: Flags, b: usize, c: u16) -> Flags {
    a.rows[b] |= c;
    a.rows[b & 1] &= { a.rows[0] = 7; a.rows[1] | 1 };
    a.rows[(b ^ 1) & 1] ^= a.rows[b];
    a.is_set |= a.rows[b] & 1 == 1;
    a.is_set ^= told("value of a field", a.is_set);
    a
}

impl Flags {
    pub fn toggle(&mut self, mask: u16) -> bool {
        self.rows[0] ^= mask;
        self.is_set ^= mask & 1 != 0;
        self.is_set
    }

    pub fn toggle_twice(&mut self, mask: u16) -> bool {
        self.toggle(mask) ^ self.toggle(!mask) | self.toggle(mask)
    }
}

pub fn typed_later(a: &[u16], b: bool) -> Option<u16> {
    let mut found = None;
    let mut is_found = None;
    for value in a {
        match found {
            Some(last) => {
                let both = last & value;
                if both != 0 {
                    found = Some(both | 1);
                }
            }
            None => found = Some(!value),
        }
        match is_found {
            Some(last) => is_found = Some(last ^ true),
            None => is_found = Some(b),
        }
    }
    match is_found {
        Some(true) => found,
        _ => None,
    }
}

pub fn patterns(a: u8, b: u8) -> u8 {
    match a {
        1 | 2 | 4 => a | b,
        3 | 5..=9 if a & b == a | 1 => a ^ b,
        _ => b,
    }
}
