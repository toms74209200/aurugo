fn applied<F: Fn(u8) -> u8>(change: F) -> u8 {
    change(1)
}
