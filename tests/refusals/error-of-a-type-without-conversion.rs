enum AppError {
    Code(u8),
}

impl From<u8> for AppError {
    fn from(code: u8) -> Self {
        AppError::Code(code)
    }
}

fn f(code: Result<u8, bool>) -> Result<u8, AppError> {
    Ok(code?)
}
