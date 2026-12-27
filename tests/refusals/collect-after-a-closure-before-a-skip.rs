fn after(divisors: Vec<u8>, from: usize) -> Vec<u8> {
    let shares = divisors.into_iter().map(|divisor| 100 / divisor);
    shares.skip(from).collect()
}
