fn same<T>(a: T) -> T {
    a
}

fn first(a: &[u8]) -> Option<&u8> {
    same(a.iter()).next()
}
