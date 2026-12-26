fn is_endless(a: f64) -> bool {
    match a {
        f64::INFINITY => true,
        _ => false,
    }
}
