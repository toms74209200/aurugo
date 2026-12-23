struct Counter {
    turns: u8,
}

impl PartialEq for Counter {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}
