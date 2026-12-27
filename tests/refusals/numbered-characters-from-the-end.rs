fn last(a: &str) -> Option<(usize, char)> {
    a.chars()
        .enumerate()
        .rev()
        .next()
}
