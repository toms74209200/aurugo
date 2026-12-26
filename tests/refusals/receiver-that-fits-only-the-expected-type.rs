pub struct Held<T> {
    pub value: T,
}

impl<T> Held<T> {
    fn instead(self, value: T) -> T {
        value
    }
}

pub fn word(text: &'static String) -> &'static str {
    Held::instead(Held { value: text }, "word")
}
