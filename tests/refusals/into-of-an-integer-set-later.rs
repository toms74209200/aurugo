enum Failure {
    Byte(u8),
    Number(i32),
}

impl From<u8> for Failure {
    fn from(byte: u8) -> Self {
        Failure::Byte(byte)
    }
}

impl From<i32> for Failure {
    fn from(number: i32) -> Self {
        Failure::Number(number)
    }
}

fn next(byte: u8) -> u8 {
    byte + 1
}

fn failed() -> Failure {
    let code = 1;
    let failure: Failure = code.into();
    next(code);
    failure
}
