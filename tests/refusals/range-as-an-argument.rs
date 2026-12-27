fn g(a: u8) {}

fn f(a: u8) {
    g(
        0..=a,
    );
}
