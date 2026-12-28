fn decoded(a: Vec<Result<char, u8>>) -> Result<String, u8> {
    a.into_iter().collect()
}
