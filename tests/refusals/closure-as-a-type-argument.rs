fn same<T>(a: T) -> T {
    a
}
fn sum(a: u8) -> u8 {
    let add = same(|b: u8| a + b);
    add(1)
}
