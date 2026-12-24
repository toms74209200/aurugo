fn sum(a: u8) -> u8 {
    let adding = |b: u8| move || a + b;
    let add = adding(1);
    add()
}
