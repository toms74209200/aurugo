fn read(a: &u8) -> u8 {
    *a
}

fn f(a: &mut u8) -> u8 {
    read(&a)
}
