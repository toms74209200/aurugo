fn later(a: &[u32], b: usize) -> Option<u32> {
    let pairs = a.iter().flat_map(|c| vec![c / 2, *c]);
    let first = pairs.take(b).chain(a.iter().copied());
    first.skip(1).next()
}
