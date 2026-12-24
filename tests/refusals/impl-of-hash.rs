use std::hash::Hash;

struct Counter {
    turns: u8,
}

impl Hash for Counter {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.turns.hash(state);
    }
}
