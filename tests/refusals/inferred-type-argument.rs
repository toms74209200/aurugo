fn first<T, U>(first: T, second: U) -> T {
    first
}

fn number() -> u8 {
    first::<_, bool>(1, true)
}
