pub struct Word(u8);

pub fn first(word: Word) -> u8 {
    match word {
        Word(value) => value,
    }
}
