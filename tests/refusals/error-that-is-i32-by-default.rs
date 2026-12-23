fn failed(more: bool) -> Result<bool, i64> {
    let mut result = Ok(more);
    let first = result?;
    let mut code = 2147483647;
    if more {
        code += 1;
    }
    result = Err(code);
    let second = result?;
    Ok(first && second)
}
