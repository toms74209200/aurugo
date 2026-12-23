struct Counter {
    turns: u8,
}

impl Counter {
    fn new() -> Self {
        Counter { turns: 0 }
    }

    fn turn(&mut self) {
        self.turns += 1;
    }
}

fn f() {
    Counter::new().turn();
}
