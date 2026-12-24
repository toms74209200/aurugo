fn sum(add: &mut impl FnMut(u8) -> u8) -> u8 {
    add(1)
}
