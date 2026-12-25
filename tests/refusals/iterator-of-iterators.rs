fn total(a: Vec<Vec<u8>>) -> u8 {
    let mut b = 0;
    for c in a.iter().map(|d| d.iter()) {
        b += c.sum::<u8>();
    }
    b
}
