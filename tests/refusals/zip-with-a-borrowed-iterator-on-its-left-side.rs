fn rest(a: &[u8], b: &[u8]) -> Option<u8> {
    let mut left = a.iter();
    for (x, y) in (&mut left).zip(b) {
        println!("{x} {y}");
    }
    left.next().copied()
}
