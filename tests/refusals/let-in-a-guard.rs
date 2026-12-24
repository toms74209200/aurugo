fn f(a: Option<u8>, b: Option<u8>) -> u8 {
    match a {
        Some(c) if let Some(d) = b => c + d,
        _ => 1,
    }
}
