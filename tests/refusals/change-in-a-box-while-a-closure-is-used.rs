fn first() -> u8 {
    let (a, b) = (1, 2);
    let mut shown = Box::new(&a);
    let read = || **shown;
    *shown = &b;
    read()
}
