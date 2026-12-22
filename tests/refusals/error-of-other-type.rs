fn small(a: Result<u8, u8>) -> Result<u8, u32> {
    let b =
        a?;
    Ok(b)
}
