fn checked(a: Result<u8, &'static str>) -> Result<u8, String> {
    Ok(a?)
}
