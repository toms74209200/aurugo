fn address(value: &u8) -> usize {
    let index = 1 as usize;
    index + value as *const u8 as usize
}
