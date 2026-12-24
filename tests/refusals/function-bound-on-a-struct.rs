struct Rule<F: Fn(u8) -> bool> {
    holds: F,
}
