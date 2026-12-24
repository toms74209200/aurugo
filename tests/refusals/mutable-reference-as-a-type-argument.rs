fn same<T>(a: T) -> T {
    a
}

fn f(a: &mut u8) {
    *same(a) = 1;
}
