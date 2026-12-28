use std::collections::HashMap;

struct Words {
    counts: HashMap<u8, u8>,
}

impl Words {
    fn counts(&mut self) -> &mut HashMap<u8, u8> {
        &mut self.counts
    }

    fn count(&mut self, word: u8) {
        *self.counts().entry(word).or_insert(0) += 1;
    }
}
