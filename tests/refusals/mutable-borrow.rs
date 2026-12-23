struct Pair {
    first: u8,
}

fn f(mut a: Pair) -> u8 {
    let b = &mut a;
    b.first = 1;
    a.first
}
