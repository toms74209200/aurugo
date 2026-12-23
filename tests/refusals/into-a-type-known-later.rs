enum AppError {
    Code(u8),
}

impl From<u8> for AppError {
    fn from(code: u8) -> Self {
        AppError::Code(code)
    }
}

fn f(code: u8) -> AppError {
    let error = code.into();
    error
}
