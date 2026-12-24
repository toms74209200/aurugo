fn f(a: &mut u8) {
    let mut b = a;
    let c = &mut b;
    **c = 1;
}
