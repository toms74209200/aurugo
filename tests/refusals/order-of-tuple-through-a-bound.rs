fn is_less<T: PartialOrd>(a: T, b: T) -> bool {
    a < b
}

fn implies(a: (u8, u8), b: (u8, u8)) -> bool {
    !is_less(b, a)
}
