fn is_digit(a: u8) -> bool {
    match a {
        0..=9 => true,
        _ => false,
    }
}
