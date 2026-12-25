fn twice(a: &[u8]) -> u8 {
    let b = a.iter();
    let c = b.clone();
    b.sum::<u8>() + c.sum::<u8>()
}
