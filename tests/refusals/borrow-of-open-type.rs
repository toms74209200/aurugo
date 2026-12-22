fn is_none(a: &Option<&'static str>) -> bool {
    match None {
        Some(b) => is_none(&b),
        None => true,
    }
}
