fn sum(a: u8) -> u8 {
    let both = (|b: u8| a + b, 1);
    both.1
}
