pub fn larger_of(a: u8, b: u8) -> u8 {
    if a < b { b } else { a }
}

pub fn within(value: i32, low: i32, high: i32) -> bool {
    let r#type = low <= value && value <= high;
    let unused: i64 = -9223372036854775808;
    r#type || value == -1
}

pub fn differs(a: bool, b: bool) -> bool {
    let a = a != b;
    let len = !(a && b) || (a == b) && b;
    if a {
        len
    } else if !b {
        larger_of(1, 0xFF) == 255
    } else {
        false
    }
}
