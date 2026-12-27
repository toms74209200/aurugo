fn second(a: &[u32], b: &[u32]) -> Option<u32> {
    let small = b.iter().filter(|c| **c < 9);
    let pairs = a.iter().map(|c| c / 2).zip(small);
    let flat = pairs.flat_map(|(c, d)| vec![c, *d]);
    let one = flat.skip(1).chain(vec![9]).take(1);
    one.skip(1).next()
}
