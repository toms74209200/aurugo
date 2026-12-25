pub trait Source<'a>: 'a {
    fn text(&self) -> &'a str;

    fn length<'b>(&'b self) -> usize {
        self.text().len()
    }
}

pub trait Joined<'a, 'b> {
    fn joined(&self, with: &'b str) -> Vec<&'b str>;
    fn start(&self) -> &'a str;
}

#[derive(Clone)]
pub struct Line<'a> {
    pub text: &'a str,
}

pub enum Unit {
    First,
    Second,
}

impl<'a> Source<'a> for Line<'a> {
    fn text(&self) -> &'a str {
        self.text
    }
}

impl<'a, 'b> Joined<'a, 'b> for Line<'a> {
    fn joined(&self, with: &'b str) -> Vec<&'b str> {
        vec![with, with]
    }

    fn start(&self) -> &'a str {
        self.text
    }
}

impl Source<'static> for Unit {
    fn text(&self) -> &'static str {
        match self {
            Unit::First => "first",
            Unit::Second => "second",
        }
    }

    fn length<'b>(&'b self) -> usize {
        1
    }
}

pub struct Kept<'a, T: Source<'a>> {
    pub of: T,
    pub before: &'a str,
}

pub enum Choice<'a, T>
where
    T: 'a + Source<'a>,
{
    Of(T),
    Plain(&'a str),
}

impl<'a, T: Source<'a>> Kept<'a, T> {
    pub fn longer(&self) -> &'a str {
        if self.of.length() < self.before.len() {
            self.before
        } else {
            self.of.text()
        }
    }

    pub fn beside<U>(&self, other: &U) -> Vec<&'a str>
    where
        U: Source<'a> + 'a,
    {
        vec![self.of.text(), other.text()]
    }
}

impl<'a, T: 'a + Source<'a>> Source<'a> for Kept<'a, T> {
    fn text(&self) -> &'a str {
        self.longer()
    }
}

impl<'a, T: Source<'a>> Choice<'a, T> {
    pub fn text(&self) -> &'a str {
        match self {
            Choice::Of(of) => of.text(),
            Choice::Plain(text) => text,
        }
    }
}

pub fn text_of<'a, T: Source<'a>>(source: &T) -> &'a str {
    source.text()
}

pub fn both<'a, T>(first: T, second: impl Source<'a> + 'a) -> Vec<&'a str>
where
    T: Clone + Source<'a>,
{
    let copy = first.clone();
    vec![copy.text(), second.text()]
}

pub fn joined_length<'a, 'b, T: Source<'a> + Joined<'a, 'b>>(of: &T, with: &'b str) -> usize {
    of.joined(with).len() + of.start().len() + of.length()
}

pub fn length(source: &impl Source<'static>) -> usize {
    source.length() + source.text().len()
}

pub fn any_length(source: &dyn Source<'_>) -> usize {
    source.text().len()
}

pub fn repeated<T>(of: &T, with: &str) -> usize
where
    for<'a> T: Joined<'static, 'a>,
{
    T::joined(of, with).len()
}

pub fn repeated_by_any(of: &impl for<'a> Joined<'static, 'a>) -> usize {
    let with = "with".to_string();
    of.joined(&with).len()
}

pub fn changed<F: for<'a> Fn(&'a Line<'static>) -> &'a str>(line: &Line<'static>, by: F) -> usize {
    by(line).len()
}

pub fn by_path<'a, T: Source<'a>>(first: &T, second: &Line<'a>) -> Vec<&'a str> {
    vec![
        T::text(first),
        <T as Source<'a>>::text(first),
        <Line<'a> as Source<'a>>::text(second),
        Source::<'a>::text(second),
        text_of::<Line<'a>>(second),
    ]
}

pub fn of_dyn<'a>(source: &dyn Source<'a>, boxed: Box<dyn 'a + Source<'a>>) -> usize {
    source.length() + boxed.length()
}
