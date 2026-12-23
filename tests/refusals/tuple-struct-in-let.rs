pub struct Word(u8);

pub fn first(word: Word) -> u8 {
    let Word(value) = word;
    value
}
