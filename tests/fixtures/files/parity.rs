pub fn is_even(a: u8) -> bool {
    if a == 0 { true } else { self::other::is_odd(a - 1) }
}

pub use other::is_odd;

mod other {
    pub fn is_odd(a: u8) -> bool {
        if a == 0 { false } else { super::is_even(a - 1) }
    }
}
