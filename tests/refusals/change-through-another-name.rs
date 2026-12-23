struct Counter {
    turns: u8,
}

impl Counter {
    fn turn(&mut self) {
        let other = self;
        other.turns = 1;
    }
}
