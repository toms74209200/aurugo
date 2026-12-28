use std::num::{ParseFloatError, ParseIntError};

pub enum Failure {
    Integer(ParseIntError),
    Float(ParseFloatError),
}

impl From<ParseIntError> for Failure {
    fn from(e: ParseIntError) -> Self {
        Failure::Integer(e)
    }
}

impl From<ParseFloatError> for Failure {
    fn from(e: ParseFloatError) -> Self {
        Failure::Float(e)
    }
}

pub fn doubled(text: &str) -> Result<u8, Failure> {
    let number = text.parse()?;
    let doubled: u8 = twice(number);
    Ok(doubled)
}

fn twice(number: u8) -> u8 {
    number * 2
}
