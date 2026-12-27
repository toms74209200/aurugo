fn shares(divisors: &[u8], names: Vec<String>) -> Vec<(u8, String)> {
    divisors
        .iter()
        .map(|divisor| 100 / divisor)
        .zip(names)
        .collect()
}
