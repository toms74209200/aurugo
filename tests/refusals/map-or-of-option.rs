fn half(a: Option<u8>) -> u8 {
    a.map_or(0, |value| value / 2)
}
