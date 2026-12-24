fn sum(add: Box<dyn Fn(u8) -> u8>) -> u8 {
    add(1)
}
