struct Counter {
    turns: u8,
}

impl Clone for Counter {
    fn clone(&self) -> Self {
        Counter { turns: 0 }
    }

    fn clone_from(&mut self, source: &Self) {
        self.turns = source.turns;
    }
}
