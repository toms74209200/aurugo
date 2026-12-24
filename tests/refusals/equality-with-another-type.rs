struct Counter {
    turns: u8,
}

impl PartialEq<u8> for Counter {
    fn eq(&self, other: &u8) -> bool {
        self.turns == *other
    }
}
