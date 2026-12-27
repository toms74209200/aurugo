fn copied(a: &[u32], b: &mut Vec<u32>) {
    a.iter().fold(b, |b, c| {
        b.push(*c);
        b
    });
}
