fn reversed(mut numbers: Vec<u8>) -> Vec<u8> {
    numbers.sort_by(|a, b| b.cmp(a));
    numbers
}
