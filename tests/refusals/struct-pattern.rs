struct S {
    a: u8,
}

fn f(s: S) -> u8 {
    match s {
        S { a } => a,
    }
}
