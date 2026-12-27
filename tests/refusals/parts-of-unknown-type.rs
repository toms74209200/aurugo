fn parts(a: &str) -> usize {
    let count = |sought| {
        a.split(
            sought,
        )
        .collect::<Vec<_>>()
        .len()
    };
    count(',')
}
