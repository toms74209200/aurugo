#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Side {
    pub length: u8,
}

impl Side {
    pub fn new(length: u8) -> Self {
        Side { length }
    }
}
