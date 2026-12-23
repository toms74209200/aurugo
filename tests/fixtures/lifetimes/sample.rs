#[derive(Clone, PartialEq)]
pub struct Reader<'a> {
    pub text: &'a str,
    pub words: &'a [String],
    pub read: usize,
}

pub enum Token<'a, 'b> {
    Word(&'a String),
    Rest(Reader<'b>),
    End,
}

pub trait Source<'a> {
    fn text(&self) -> &'a str;
}

impl<'a> Reader<'a> {
    pub fn new(text: &'a str, words: &'a [String]) -> Self {
        Reader { text, words, read: 0 }
    }

    pub fn next(&mut self) -> Option<&'a String> {
        let word = self.words.get(self.read);
        self.read += 1;
        word
    }

    pub fn longer<'b>(&'b self, other: &'b Reader<'a>) -> &'b Reader<'a> {
        if self.text.len() < other.text.len() {
            other
        } else {
            self
        }
    }
}

impl<'a> Source<'a> for Reader<'a> {
    fn text(&self) -> &'a str {
        self.text
    }
}

impl Token<'_, '_> {
    pub fn length(&self) -> usize {
        match self {
            Token::Word(word) => word.len(),
            Token::Rest(reader) => reader.text.len(),
            Token::End => 0,
        }
    }
}

pub fn token_of<'a, 'b: 'a>(word: Option<&'a String>, rest: Reader<'b>) -> Token<'a, 'b> {
    match word {
        Some(word) => Token::Word(word),
        None => {
            if rest.text.is_empty() {
                Token::End
            } else {
                Token::Rest(rest)
            }
        }
    }
}

pub fn boxed<'a>(text: &'a str, words: &'a [String]) -> Box<dyn Source<'a> + 'a> {
    Box::new(Reader { text, words, read: 1 })
}

pub fn lengths(text: &'static str, words: &[String]) -> Vec<usize> {
    let mut reader = Reader::new(text, words);
    let mut lengths = Vec::new();
    while reader.read < 4 {
        let next = reader.next();
        lengths.push(token_of(next, reader.clone()).length());
    }
    let none = Vec::new();
    let empty = Reader::new("", &none);
    lengths.push(token_of(None, empty.clone()).length());
    lengths.push(reader.longer(&empty).text.len());
    lengths.push(empty.longer(&reader).text().len());
    lengths.push(boxed(text, words).text().len());
    lengths
}
