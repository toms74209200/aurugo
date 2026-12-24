fn f(a: &mut u8, b: u8) {
    match (a, b) {
        (a, 1) => *a = 2,
        _ => {}
    }
}
