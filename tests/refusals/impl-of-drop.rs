struct Guard {
    turns: u8,
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.turns = 0;
    }
}
