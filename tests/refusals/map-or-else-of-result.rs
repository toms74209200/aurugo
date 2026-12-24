fn half(a: Result<u8, u8>) -> u8 {
    a.map_or_else(|error| error, |value| value / 2)
}
