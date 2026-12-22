fn half(a: u8) -> u8 {
    a / 2
}

fn halves(a: Option<u8>) -> Option<u8> {
    a.map(half)
}
