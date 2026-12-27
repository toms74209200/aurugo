fn found(s: &str) -> Option<usize> {
    let find = |sought| {
        s.find(
            sought,
        )
    };
    find("a")
}
