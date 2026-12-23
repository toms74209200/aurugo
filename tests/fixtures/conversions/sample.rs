#[derive(Clone, PartialEq)]
pub enum ParseError {
    Empty,
    Long(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum RangeError {
    Low,
    High,
}

#[derive(Clone, PartialEq)]
pub enum AppError {
    Parse(ParseError),
    Range(RangeError),
    Text(String),
    Code(u8),
    Codes(Vec<u8>),
}

impl From<ParseError> for AppError {
    fn from(error: ParseError) -> Self {
        AppError::Parse(error)
    }
}

impl From<RangeError> for AppError {
    fn from(error: RangeError) -> Self {
        Self::Range(error)
    }
}

impl From<&str> for AppError {
    fn from(text: &str) -> Self {
        if text.is_empty() {
            return ParseError::Empty.into();
        }
        AppError::Text(text.to_string())
    }
}

impl From<String> for AppError {
    fn from(text: String) -> AppError {
        Self::Text(text)
    }
}

impl From<u8> for AppError {
    fn from(code: u8) -> Self {
        AppError::Code(code)
    }
}

impl std::convert::From<Vec<u8>> for AppError {
    fn from(codes: Vec<u8>) -> Self {
        AppError::Codes(codes)
    }
}

pub struct Celsius {
    pub degrees: i32,
}

pub struct Kelvin {
    pub degrees: i32,
}

impl From<Celsius> for Kelvin {
    fn from(celsius: Celsius) -> Self {
        Kelvin {
            degrees: celsius.degrees + 273,
        }
    }
}

impl From<Kelvin> for Celsius {
    fn from(kelvin: Kelvin) -> Self {
        Celsius {
            degrees: kelvin.degrees - 273,
        }
    }
}

pub struct Level {
    pub value: i32,
}

impl From<i32> for Level {
    fn from(value: i32) -> Self {
        Level { value }
    }
}

impl From<i16> for Level {
    fn from(value: i16) -> Self {
        Level { value: 0 }
    }
}

impl From<Option<i32>> for Level {
    fn from(value: Option<i32>) -> Self {
        match value {
            Some(value) => Level { value },
            None => Level { value: -1 },
        }
    }
}

fn parsed(text: &str) -> Result<usize, ParseError> {
    match text.len() {
        0 => Err(ParseError::Empty),
        length => {
            if length > 5 {
                Err(ParseError::Long(length))
            } else {
                Ok(length)
            }
        }
    }
}

fn checked(length: usize) -> Result<usize, RangeError> {
    if length < 2 {
        return Err(RangeError::Low);
    }
    if length > 4 { Err(RangeError::High) } else { Ok(length * 2) }
}

fn coded(length: usize) -> Result<usize, u8> {
    if length == 6 { Err(6) } else { Ok(length) }
}

fn told(length: usize) -> Result<usize, &'static str> {
    if length == 8 { Err("eight") } else { Ok(length) }
}

pub fn read(text: &str) -> Result<usize, AppError> {
    let length = parsed(text)?;
    let doubled = checked(length)? + coded(checked(length)?)?;
    let same = same(doubled)?;
    if same == 12 {
        return Err("twelve".into());
    }
    Ok(told(length * 2)? + same)
}

fn same(value: usize) -> Result<usize, AppError> {
    Ok(value)
}

pub fn codes(code: u8) -> Vec<AppError> {
    let codes = vec![code, 1];
    let text = "text".to_string();
    let range: AppError = RangeError::High.into();
    vec![
        AppError::from(code),
        AppError::from(7),
        AppError::from(codes),
        AppError::from("other"),
        AppError::from(text),
        AppError::from(ParseError::Long(3)),
        range,
        "".into(),
    ]
}

pub fn warmer(degrees: i32) -> i32 {
    let kelvin = Kelvin::from(Celsius { degrees });
    let kelvin = Kelvin {
        degrees: kelvin.degrees * 2,
    };
    let celsius: Celsius = kelvin.into();
    celsius.degrees
}

pub fn levels(value: i32) -> i32 {
    let short: i16 = 9;
    let first = Level::from(5).value * 1000 + Level::from(value).value;
    first + Level::from(Some(3)).value * 100 + Level::from(None).value + Level::from(short).value
}

pub fn refused(text: &str) -> Result<usize, AppError> {
    if text.is_empty() {
        return Err(RangeError::Low.into());
    }
    match parsed(text) {
        Ok(length) => Ok(length),
        Err(error) => Err(error.into()),
    }
}
