pub struct Point {
    x: u8,
}

impl Point {
    pub fn first(self) -> u8 {
        match self {
            Self { x } => x,
        }
    }
}
