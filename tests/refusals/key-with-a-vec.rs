use std::collections::HashMap;

#[derive(PartialEq, Eq, Hash)]
pub struct Word {
    pub letters: Vec<u8>,
}

pub struct Index {
    pub words: HashMap<Word, u8>,
}
