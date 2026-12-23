fn is_less<T: PartialOrd>(a: T, b: T) -> bool {
    a < b
}

fn implies(a: bool, b: bool) -> bool {
    !is_less(b, a)
}
