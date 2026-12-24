fn sum(add: &dyn Fn(u8) -> u8) -> u8 {
    add(1)
}
