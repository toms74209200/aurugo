fn adding(a: u8) -> impl Fn(u8) -> u8 {
    move |b| a + b
}
