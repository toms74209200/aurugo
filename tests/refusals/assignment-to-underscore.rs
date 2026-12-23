fn g() -> u8 {
    1
}

fn f(a: u8) -> u8 {
    _ = g();
    a
}
