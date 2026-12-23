fn is_small(a: u8) -> bool {
    match a {
        0..=LARGEST => true,
        _ => false,
    }
}
