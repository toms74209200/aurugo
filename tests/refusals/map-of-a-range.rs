fn f(a: u8) -> Vec<u8> {
    let b =
        (0..a).map(|b| b / 2);
    b.collect()
}
