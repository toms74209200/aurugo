fn last(a: &str) -> Option<char> {
    a.chars()
        .rev()
        .next()
}
