fn quotient(a: u32, b: u32) -> String {
    let whole = a as u64;
    let quotient = whole as f64 / b as f64;
    quotient.to_string()
}
