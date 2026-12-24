fn product(a: u64, b: u64) -> u64 {
    let wide =
        a as u128 * b as u128;
    (wide >> 64) as u64
}
