pub fn or_of_and(a: bool, b: bool, c: bool) -> bool {
    a || b && c
}

pub fn and_of_or(a: bool, b: bool, c: bool) -> bool {
    (a || b) && c
}

pub fn equal_on_the_left(a: bool, b: bool, c: bool) -> bool {
    (a == b) != c
}

pub fn equal_on_the_right(a: bool, b: bool, c: bool) -> bool {
    a != (b == (c || a))
}

pub fn grouped_on_the_right(a: bool, b: bool, c: bool) -> bool {
    a && (b && c) || (a || (b || c)) == !!c
}

pub fn negated_comparison(a: i16, b: i16) -> bool {
    !(a < b) && !(-1 >= a)
}

pub fn literal_on_the_left(a: i16) -> bool {
    -5 < a && 5 > a || 0x7Fi16 == a
}

pub fn literals_only() -> bool {
    1u8 < 2 && -1 != 1i32 && true == !false
}

pub fn calls_in_calls(a: u8, b: u8) -> u8 {
    highest(highest(a, 10), highest(b, lowest()))
}

pub(crate) fn highest(a: u8, b: u8) -> u8 {
    if a > b { a } else { b }
}

pub(super) fn lowest() -> u8 {
    0
}

pub(self) fn _is_even_step(a: u8) -> bool {
    if a == 0 {
        true
    } else if a == 1 {
        !_is_even_step(0)
    } else {
        a == 2 || a == 4
    }
}

pub fn r#match(a: u8) -> bool {
    _is_even_step(a)
}
