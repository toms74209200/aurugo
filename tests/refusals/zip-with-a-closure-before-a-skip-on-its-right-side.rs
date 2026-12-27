fn paired(a: &[u8], b: &[u8]) -> Vec<(u8, u8)> {
    let shown = b.iter().map(|x| {
        println!("{x}");
        *x
    });
    let both = a.iter().chain(b).copied();
    both.zip(shown.skip(1)).collect()
}
