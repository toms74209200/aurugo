type Result<T> = std::result::Result<T, String>;

fn one() -> Result<u8> {
    Ok(1)
}
