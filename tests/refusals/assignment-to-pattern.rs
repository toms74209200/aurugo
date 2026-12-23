pub struct Pair {
    pub first: u8,
    pub second: u8,
}

fn f(pair: Pair) -> u8 {
    let a;
    let b;
    Pair {
        first: a,
        second: b,
    } = pair;
    a + b
}
