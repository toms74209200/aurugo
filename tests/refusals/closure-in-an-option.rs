fn sum(a: u8) -> bool {
    let add = Some(|b: u8| a + b);
    add.is_some()
}
