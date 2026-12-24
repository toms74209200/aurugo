fn made<T>(make: &impl Fn() -> T) -> T {
    make()
}
fn nothing() {
    let make = || {};
    let borrowed = &make;
    made(borrowed)
}
