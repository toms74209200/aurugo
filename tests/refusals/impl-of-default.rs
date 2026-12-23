struct Counter {
    turns: u8,
}

impl Default for Counter {
    fn default() -> Self {
        Counter { turns: 1 }
    }
}
