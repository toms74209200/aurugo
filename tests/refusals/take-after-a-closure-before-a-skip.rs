fn page(divisors: &[u8], from: usize) -> Vec<u8> {
    let shares = divisors.iter().map(|divisor| 100 / divisor);
    shares.skip(from).take(10).collect()
}
