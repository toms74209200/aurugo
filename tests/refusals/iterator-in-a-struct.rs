struct Rest<T> {
    left: T,
}

fn first(a: &[u8]) -> Option<&u8> {
    let mut rest = Rest { left: a.iter() };
    rest.left.next()
}
